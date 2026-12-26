//! 束ねる上位：`Event` を流れへ振り分け、`Effect` を集めるだけ（ARC-HC、構成 5.2）。

use alloc::vec::Vec;
use jockey_domain::shared::Millis;

use crate::event::{Effect, Event, UiCommand};
use crate::flows::{self, State, control_flow, key_flow, mouse_flow, settings_flow, stop_flow};
use crate::frame::{self, Frame};
use crate::settings_doc::Loaded;

/// 状態を持つ純粋な処理。I/O をしない。
#[derive(Debug)]
pub struct Engine {
    state: State,
}

impl Engine {
    /// 読んだ設定で、表示中・押下の取り直し待ちで始まる。初期の `Effect` として押下の一覧を求め、設定ファイルが
    /// 壊れていたら知らせる（APP-R-2、OV-R-7、APR-R-22、APR-R-23）。
    pub fn new(loaded: Loaded, now: Millis) -> (Self, Vec<Effect>) {
        let (state, effects) = flows::start(loaded, now);
        (Self { state }, effects)
    }

    /// 状態を変える唯一の入口。流れを呼んだ後に必ず `stop_flow::settle` を呼ぶ（構成 5.2）。
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Effect> {
        let state = &mut self.state;
        let mut effects = Vec::new();
        let changed = match event {
            Event::Key(event) => key_flow::handle(state, event, now),
            Event::Mouse(input) => mouse_flow::handle(state, input, now),
            Event::Pressed { keys, buttons } => {
                if stop_flow::accept_snapshot(state, now) {
                    key_flow::resync(state, &keys, now);
                    mouse_flow::resync(state, &buttons, now);
                }
                false
            }
            Event::InputLost => {
                effects.extend(stop_flow::lose_input(state, now));
                false
            }
            Event::Ui(command) => {
                match command {
                    UiCommand::TogglePause => control_flow::toggle_pause(state),
                    UiCommand::SetPaused(paused) => control_flow::set_paused(state, paused),
                    UiCommand::OpenSettings => effects.push(settings_flow::open(state)),
                    UiCommand::CloseSettings => effects.extend(settings_flow::close(state)),
                    UiCommand::EditSettings(settings) => {
                        effects.extend(settings_flow::edit(state, settings));
                    }
                }
                false
            }
            Event::SaveDone(result) => {
                effects.extend(settings_flow::save_done(result));
                false
            }
            Event::System(info) => {
                mouse_flow::set_system(state, info);
                false
            }
            Event::Tick => {
                key_flow::tick(state, now);
                state.list.prune(now);
                true
            }
        };
        if changed {
            effects.push(Effect::Redraw);
        }
        effects.extend(stop_flow::settle(state, now));
        effects
    }

    /// 描画モデル。長押しの秒数は `now` で数える（KEY-R-11）。見た目と位置はいま効いている設定（APR-INV-2）。
    pub fn frame(&self, now: Millis) -> Frame {
        frame::build(&self.state.list, now, &self.state.effective.appearance)
    }

    /// 次に描き直しが要る時刻。何も動かないときは `None`（NFR-2）。`Event::Tick` の後は `now` より後か `None` だが、
    /// それ以外のイベントの後は `now` 以前を返すことがある（Shell はタイマーの待ちを 1 ms 以上に丸める）。
    pub fn next_deadline(&self, now: Millis) -> Option<Millis> {
        frame::next_deadline(&self.state.list, now)
            .into_iter()
            .chain(key_flow::next_deadline(&self.state))
            .min()
    }

    /// 一時停止中か。トレイメニューのチェックとアイコンの見た目に使う（APP-R-8、APP-INV-4）。
    pub fn is_paused(&self) -> bool {
        control_flow::is_paused(&self.state)
    }
}

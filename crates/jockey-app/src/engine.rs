//! 束ねる上位：`Event` を流れへ振り分け、`Effect` を集めるだけ（ARC-HC、構成 5.2）。

use alloc::vec::Vec;
use jockey_domain::shared::Millis;

use crate::event::{Effect, Event};
use crate::flows::{self, State, control_flow, key_flow, mouse_flow, stop_flow};
use crate::frame::{self, Frame};

/// 状態を持つ純粋な処理。I/O をしない。
#[derive(Debug)]
pub struct Engine {
    state: State,
}

impl Engine {
    /// 表示中・押下の取り直し待ちで始まり、初期の `Effect` として押下の一覧を求める（APP-R-2、OV-R-7）。
    pub fn new(now: Millis) -> (Self, Vec<Effect>) {
        let (state, effects) = flows::start(now);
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
                control_flow::handle(state, command);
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

    /// 描画モデル。長押しの秒数は `now` で数える（KEY-R-11）。
    pub fn frame(&self, now: Millis) -> Frame {
        frame::build(&self.state.list, now)
    }

    /// 次に描き直しが要る時刻。何も動かないときは `None`（NFR-2）。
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

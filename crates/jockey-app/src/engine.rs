//! 束ねる上位：`Event` を流れへ振り分け、`Effect` を集めるだけ（ARC-HC、構成 5.2）。

use alloc::vec;
use alloc::vec::Vec;
use jockey_domain::shared::Millis;

use crate::event::{Effect, Event};
use crate::flows::{self, State, key_flow, mouse_flow, stop_flow};
use crate::frame::{self, Frame};

/// 状態を持つ純粋な処理。I/O をしない。
#[derive(Debug)]
pub struct Engine {
    state: State,
}

impl Engine {
    /// 押下の取り直し待ちで始まり、初期の `Effect` として押下の一覧を求める（OV-R-7）。
    pub fn new(now: Millis) -> (Self, Vec<Effect>) {
        let (state, effects) = flows::start(now);
        (Self { state }, effects)
    }

    /// 状態を変える唯一の入口。
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Effect> {
        let state = &mut self.state;
        let changed = match event {
            Event::Key(event) => key_flow::handle(state, event, now),
            Event::Mouse(input) => mouse_flow::handle(state, input, now),
            Event::Pressed(keys) => {
                if stop_flow::accept_snapshot(state, now) {
                    key_flow::resync(state, keys);
                }
                false
            }
            Event::Tick => {
                state.list.prune(now);
                true
            }
        };
        if changed {
            vec![Effect::Redraw]
        } else {
            Vec::new()
        }
    }

    pub fn frame(&self, now: Millis) -> Frame {
        frame::build(&self.state.list, now)
    }

    /// 次に描き直しが要る時刻。何も動かないときは `None`（NFR-2）。
    pub fn next_deadline(&self, now: Millis) -> Option<Millis> {
        self.state.list.next_deadline(now)
    }
}

//! 機能ごとの流れ。流れどうしは呼ばない（構成 6 節）。

pub(crate) mod control_flow;
pub(crate) mod key_flow;
pub(crate) mod mouse_flow;
pub(crate) mod stop_flow;

use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroUsize;
use jockey_domain::control::AppState;
use jockey_domain::display::{DisplayList, Timing};
use jockey_domain::key::KeyState;
use jockey_domain::mouse::{DoubleClickSpec, MouseState};
use jockey_domain::shared::{Millis, Span, StopState};

use crate::event::Effect;
use crate::item::Item;
use stop_flow::ResyncState;

/// 同時表示数の上限（KEY-R-13。R1 の固定値）。
const CAPACITY: NonZeroUsize = NonZeroUsize::new(5).unwrap();
/// 表示時間とフェード（OV-R-4。R1 の固定値）。
const TIMING: Timing = Timing::new(Span::from_ms(2000), Span::from_ms(300));

/// `Engine` が持つ状態。流れが読み書きする。
#[derive(Debug)]
pub(crate) struct State {
    pub(crate) keys: KeyState,
    pub(crate) mouse: MouseState,
    pub(crate) control: AppState,
    pub(crate) list: DisplayList<Item>,
    pub(crate) resync: ResyncState,
    /// 直前の Event の後の表示停止。変えるのは `stop_flow::settle` だけ（構成 5.2）。
    pub(crate) stop: StopState,
    pub(crate) double_click: DoubleClickSpec,
}

/// 表示中（APP-R-2）・取り直し待ち（OV-R-7）で始める。
pub(crate) fn start(now: Millis) -> (State, Vec<Effect>) {
    let (resync, effect) = stop_flow::await_snapshot(now);
    let state = State {
        keys: KeyState::default(),
        mouse: MouseState::default(),
        control: AppState::default(),
        list: DisplayList::new(CAPACITY, TIMING),
        resync,
        stop: StopState::default(),
        double_click: DoubleClickSpec::default(),
    };
    (state, vec![effect])
}

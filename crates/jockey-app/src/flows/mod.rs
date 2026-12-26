//! 機能ごとの流れ。流れどうしは呼ばない（構成 6 節）。

pub(crate) mod key_flow;
pub(crate) mod mouse_flow;
pub(crate) mod stop_flow;

use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroUsize;
use jockey_domain::display::{DisplayList, Timing};
use jockey_domain::key::KeyState;
use jockey_domain::shared::{Millis, Span};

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
    pub(crate) list: DisplayList<Item>,
    pub(crate) resync: ResyncState,
}

pub(crate) fn start(now: Millis) -> (State, Vec<Effect>) {
    let (resync, effect) = stop_flow::start(now);
    let state = State {
        keys: KeyState::default(),
        list: DisplayList::new(CAPACITY, TIMING),
        resync,
    };
    (state, vec![effect])
}

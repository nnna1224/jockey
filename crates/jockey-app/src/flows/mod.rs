//! 機能ごとの流れ。流れどうしは呼ばない（構成 6 節）。

pub(crate) mod control_flow;
pub(crate) mod key_flow;
pub(crate) mod mouse_flow;
pub(crate) mod settings_flow;
pub(crate) mod stop_flow;

use alloc::vec::Vec;
use core::num::NonZeroUsize;
use jockey_domain::control::{AppState, SettingsWindow};
use jockey_domain::display::{DisplayList, Timing};
use jockey_domain::key::KeyState;
use jockey_domain::mouse::{DoubleClickSpec, MouseState};
use jockey_domain::shared::{Millis, Span, StopState};

use crate::event::Effect;
use crate::item::Item;
use crate::settings_doc::{Loaded, Settings};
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
    /// いま効いている設定（`EffectiveSettings`。APR-INV-2）。変えるのは `settings_flow` だけ。
    pub(crate) effective: Settings,
    /// 設定ウィンドウと編集中の値（`Draft`）。変えるのは `settings_flow` だけ。
    pub(crate) window: SettingsWindow<Settings>,
    /// 書き込みを求めて結果を待っている値（`Event::SaveDone` で効かせる）。
    pub(crate) saving: Option<Settings>,
}

/// 読んだ設定で、表示中（APP-R-2）・取り直し待ち（OV-R-7）で始める。
pub(crate) fn start(loaded: Loaded, now: Millis) -> (State, Vec<Effect>) {
    let (resync, effect) = stop_flow::await_snapshot(now);
    let effects = core::iter::once(effect)
        .chain(settings_flow::start(&loaded))
        .collect();
    let state = State {
        keys: KeyState::default(),
        mouse: MouseState::default(),
        control: AppState::default(),
        list: DisplayList::new(CAPACITY, TIMING),
        resync,
        stop: StopState::default(),
        double_click: DoubleClickSpec::default(),
        effective: loaded.settings,
        window: SettingsWindow::default(),
        saving: None,
    };
    (state, effects)
}

//! 表示停止に入る・抜けるときの処理と、押下の取り直し（OV-R-2、OV-R-7、構成 5.2 の `stop_flow`・`ResyncState`）。

use jockey_domain::shared::{Millis, StopState, StopTransition, transition};

use super::State;
use crate::event::Effect;

/// 押下の取り直しの状態。変えるのはこの流れだけで、`key_flow`・`mouse_flow` は読むだけ。
#[derive(Debug)]
pub(crate) enum ResyncState {
    /// `since` 以降に作った押下の一覧を待つ。その間のキー・ボタンの押下と離しは捨てる。
    Awaiting {
        since: Millis,
    },
    Synced,
}

impl ResyncState {
    pub(crate) fn is_awaiting(&self) -> bool {
        matches!(self, ResyncState::Awaiting { .. })
    }
}

/// 取り直し待ちに入り、押下の一覧を求める（起動・表示停止の解除・取りこぼし）。
pub(crate) fn await_snapshot(now: Millis) -> (ResyncState, Effect) {
    (
        ResyncState::Awaiting { since: now },
        Effect::RequestPressedSnapshot,
    )
}

/// 待っている一覧なら待ちを終えて `true`。表示停止中の一覧（OV-R-2）、待ちの始まりより前に作った一覧、
/// 待っていないときの一覧は捨てる。
pub(crate) fn accept_snapshot(state: &mut State, made_at: Millis) -> bool {
    let ResyncState::Awaiting { since } = state.resync else {
        return false;
    };
    if state.stop.is_stopped() || made_at < since {
        return false;
    }
    state.resync = ResyncState::Synced;
    true
}

/// 入力を取りこぼしたら、ダブルクリックの 1 回目の記録を捨てて取り直し待ちに入る（ADR-0006 の 5、MOU-R-16）。
/// 表示停止中は、記録は入ったときに捨てており、解除のときに取り直すので何もしない。
pub(crate) fn lose_input(state: &mut State, now: Millis) -> Option<Effect> {
    (!state.stop.is_stopped()).then(|| {
        state.mouse.forget_click();
        state.keys.lose_input();
        restart_resync(state, now)
    })
}

fn restart_resync(state: &mut State, now: Millis) -> Effect {
    let (resync, effect) = await_snapshot(now);
    state.resync = resync;
    effect
}

/// どの Event の後でも呼ぶ。表示停止に入ったらすべてを捨て（OV-R-2、KEY-R-15、MOU-R-6）、
/// 抜けたら取り直し待ちに入る（OV-R-7、KEY-R-18、MOU-R-13）。
pub(crate) fn settle(state: &mut State, now: Millis) -> Option<Effect> {
    let current = StopState::new(state.control.is_paused());
    match transition(core::mem::replace(&mut state.stop, current), current) {
        StopTransition::Enter => {
            state.keys.stop();
            state.mouse.stop();
            state.list.clear();
            Some(Effect::Redraw)
        }
        StopTransition::Leave => Some(restart_resync(state, now)),
        StopTransition::Unchanged => None,
    }
}

//! 押下の取り直し（OV-R-7、構成 5.2 の `ResyncState`）。反復 1 は起動時の取り直し待ちだけを持つ。

use jockey_domain::shared::Millis;

use super::State;
use crate::event::Effect;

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

pub(crate) fn start(now: Millis) -> (ResyncState, Effect) {
    (
        ResyncState::Awaiting { since: now },
        Effect::RequestPressedSnapshot,
    )
}

/// 待っている一覧なら待ちを終えて `true`。待ちの始まりより前に作った一覧と、待っていないときの一覧は捨てる。
pub(crate) fn accept_snapshot(state: &mut State, made_at: Millis) -> bool {
    let ResyncState::Awaiting { since } = state.resync else {
        return false;
    };
    if made_at < since {
        return false;
    }
    state.resync = ResyncState::Synced;
    true
}

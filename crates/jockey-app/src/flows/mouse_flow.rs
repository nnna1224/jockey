//! F2 の流れ：マウス入力のラベルを表示列に反映する（構成 5.2）。

use jockey_domain::mouse::{self, MouseAction, MouseInput};
use jockey_domain::shared::Millis;

use super::State;
use crate::item::Item;

/// 表示列の見た目が変わったら `true`。取り直し待ちの間はボタンの押下・離しを捨て、ホイールは通す（OV-R-7、MOU-R-13）。
pub(crate) fn handle(state: &mut State, input: MouseInput, now: Millis) -> bool {
    let awaiting = state.resync.is_awaiting();
    match mouse::recognize(input, state.keys.held_modifiers()) {
        MouseAction::Release(button) => {
            if !awaiting {
                state
                    .list
                    .release_held(now, |item| item.is_label_of(button));
            }
            false
        }
        MouseAction::Press(_) if awaiting => false,
        MouseAction::Press(label) => {
            remove_modifier_only(state);
            state.list.push_held(Item::Mouse(label), now);
            true
        }
        MouseAction::Turn(label) => {
            remove_modifier_only(state);
            state.list.push_released(Item::Mouse(label), now);
            true
        }
    }
}

/// 修飾キー単独の項目を、ラベルを足す前に消す（KEY-R-10、OV-R-6）。
fn remove_modifier_only(state: &mut State) {
    if state.keys.on_mouse() {
        state.list.remove_held(Item::is_modifier_only);
    }
}

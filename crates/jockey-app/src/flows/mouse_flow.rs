//! F2 の流れ：マウス入力のラベルを表示列に反映する（構成 5.2）。

use jockey_domain::mouse::{MouseAction, MouseInput, PressedButtons};
use jockey_domain::shared::Millis;

use super::State;
use crate::event::SystemInfo;
use crate::item::Item;

/// 表示列の見た目が変わったら `true`。表示停止中は捨てる（OV-R-2、MOU-R-6）。取り直し待ちの間は
/// ボタンの押下・離しを捨て、ホイールは通す（OV-R-7、MOU-R-13）。
pub(crate) fn handle(state: &mut State, input: MouseInput, now: Millis) -> bool {
    let is_button = !matches!(input, MouseInput::Wheel(_));
    if state.stop.is_stopped() || (is_button && state.resync.is_awaiting()) {
        return false;
    }
    let modifiers = state.keys.held_modifiers();
    let Some(action) = state.mouse.apply(input, modifiers, state.double_click, now) else {
        return false;
    };
    match action {
        MouseAction::Press(label) => {
            remove_modifier_only(state);
            state.list.push_held(Item::Mouse(label), now);
        }
        MouseAction::Double(button, label) => {
            remove_modifier_only(state);
            // 1 回目のラベルを同じ位置で置き換え、押し出されていれば足す（MOU-R-16）
            let list = &mut state.list;
            if let Some(item) =
                list.rehold_newest(|item| item.is_label_of(button), Item::Mouse(label), now)
            {
                list.push_held(item, now);
            }
        }
        MouseAction::Turn(label) => {
            remove_modifier_only(state);
            state.list.push_released(Item::Mouse(label), now);
        }
        MouseAction::Release(button) => {
            state
                .list
                .release_held(now, |item| item.is_label_of(button));
            return false;
        }
    }
    true
}

/// 修飾キー単独の項目を、ラベルを足す前に消す（KEY-R-10、OV-R-6）。
fn remove_modifier_only(state: &mut State) {
    if state.keys.on_mouse() {
        state.list.remove_held(Item::is_modifier_only);
    }
}

/// 押下の一覧で押下状態を合わせ、離したとみなしたボタンのラベルを一覧の時刻で離す（ADR-0006 の 5）。
pub(crate) fn resync(state: &mut State, buttons: &PressedButtons, now: Millis) {
    for button in state.mouse.resync(buttons) {
        state
            .list
            .release_held(now, |item| item.is_label_of(button));
    }
}

/// 次のクリックからダブルクリックの判定に使う値を差し替える（MOU-R-16）。
pub(crate) fn set_system(state: &mut State, info: SystemInfo) {
    state.double_click = info.double_click;
}

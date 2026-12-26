//! F1 の流れ：キー入力を認識して表示列に反映する（構成 5.2）。

use jockey_domain::key::{KeyAction, KeyEvent, PressedKeys};
use jockey_domain::shared::Millis;

use super::State;
use crate::item::Item;

/// 表示列の見た目が変わったら `true`。取り直し待ちの間は捨てる（OV-R-7、KEY-R-18）。
pub(crate) fn handle(state: &mut State, event: KeyEvent, now: Millis) -> bool {
    if state.resync.is_awaiting() {
        return false;
    }
    let Some(action) = state.keys.recognize(event) else {
        return false;
    };
    let list = &mut state.list;
    match action {
        KeyAction::Add(stroke) => list.push_held(Item::Key(stroke), now),
        KeyAction::Replace(stroke) => list.replace_held(Item::is_modifier_only, Item::Key(stroke)),
        KeyAction::Release(key) => {
            list.release_held(now, |item| item.is_key_item_of(key));
            return false;
        }
        KeyAction::ReleaseModifierOnly => {
            list.release_held(now, Item::is_modifier_only);
            return false;
        }
    }
    true
}

pub(crate) fn resync(state: &mut State, keys: PressedKeys) {
    state.keys.resync(keys);
}

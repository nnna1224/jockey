//! F1 の流れ：キー入力を認識して表示列に反映する（構成 5.2）。

use jockey_domain::display::DisplayList;
use jockey_domain::key::{KeyAction, KeyEvent, PressedKeys};
use jockey_domain::shared::Millis;

use super::State;
use crate::item::Item;

/// 表示列の見た目が変わったら `true`。表示停止中（OV-R-2）と取り直し待ちの間（OV-R-7、KEY-R-18）は捨てる。
pub(crate) fn handle(state: &mut State, event: KeyEvent, now: Millis) -> bool {
    if state.stop.is_stopped() || state.resync.is_awaiting() {
        return false;
    }
    state
        .keys
        .recognize(event)
        .is_some_and(|action| apply(&mut state.list, action, now))
}

/// 押下の一覧で追跡を合わせ、離したとみなしたキーの項目を一覧の時刻で離す（ADR-0006 の 5）。
pub(crate) fn resync(state: &mut State, keys: &PressedKeys, now: Millis) {
    for action in state.keys.resync(keys) {
        apply(&mut state.list, action, now);
    }
}

/// `KeyAction` を表示列に反映し、見た目が変わったら `true`。組み合わせ・文字に置き換えた項目は、
/// 長押しの秒数をその通常キーを押した時刻から数える（KEY-R-11）。
fn apply(list: &mut DisplayList<Item>, action: KeyAction, now: Millis) -> bool {
    match action {
        KeyAction::Add(stroke) => list.push_held(Item::key(stroke, now), now),
        KeyAction::Replace(stroke) => {
            list.replace_held(Item::is_modifier_only, Item::key(stroke, now));
        }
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

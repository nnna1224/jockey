//! F1 の流れ：キー入力を認識して表示列に反映する（構成 5.2）。

use alloc::vec::Vec;
use jockey_domain::display::DisplayList;
use jockey_domain::key::{KeyAction, KeyEvent, PressedKeys, Shown};
use jockey_domain::shared::Millis;

use super::State;
use crate::item::{HOLD_THRESHOLD, Item};

/// 表示列の見た目が変わったら `true`。表示停止中（OV-R-2）と取り直し待ちの間（OV-R-7、KEY-R-18）は捨てる。
/// 先に、しきい値が経った残ったキーの項目を足す（KEY-R-22）。
pub(crate) fn handle(state: &mut State, event: KeyEvent, now: Millis) -> bool {
    if state.stop.is_stopped() || state.resync.is_awaiting() {
        return false;
    }
    let settled = settle(state, now);
    let list = &mut state.list;
    let held: Vec<_> = list.held().filter_map(Item::stroke).collect();
    let merge_target = list
        .held()
        .filter(|item| item.is_long_held_keys(now))
        .filter_map(Item::stroke)
        .last();
    let action = state
        .keys
        .recognize(event, now, &Shown::new(held, merge_target));
    action.is_some_and(|action| apply(list, action, now)) || settled
}

/// 時間の経過で、残ったキーの項目を足す（KEY-R-22。`Event::Tick`）。
pub(crate) fn tick(state: &mut State, now: Millis) {
    settle(state, now);
}

/// 残ったキーの項目を足す時刻（KEY-R-22、構成 7 節）。
pub(crate) fn next_deadline(state: &State) -> Option<Millis> {
    state.keys.leftover_deadline(HOLD_THRESHOLD)
}

/// 押下の一覧で追跡を合わせ、離したとみなしたキーの項目を一覧の時刻で離す（ADR-0006 の 5）。
pub(crate) fn resync(state: &mut State, keys: &PressedKeys, now: Millis) {
    for action in state.keys.resync(keys) {
        apply(&mut state.list, action, now);
    }
}

fn settle(state: &mut State, now: Millis) -> bool {
    state
        .keys
        .settle_leftover(now, HOLD_THRESHOLD)
        .is_some_and(|action| apply(&mut state.list, action, now))
}

/// `KeyAction` を表示列に反映し、見た目が変わったら `true`。置き換え・まとめた項目は、長押しの秒数を
/// その時刻から数え直す（KEY-R-11）。
fn apply(list: &mut DisplayList<Item>, action: KeyAction, now: Millis) -> bool {
    match action {
        KeyAction::Add(stroke, since) => list.push_held(Item::key(stroke, since), now),
        KeyAction::Replace(stroke) => {
            list.replace_held(Item::is_modifier_only, Item::key(stroke, now));
        }
        KeyAction::Merge(stroke) => {
            // `handle` が渡したまとめる先と同じ項目を消してから足すので、押し出しは起きない（KEY-R-13, KEY-R-21）
            list.remove_newest_held(|item| item.is_long_held_keys(now));
            list.push_held(Item::key(stroke, now), now);
        }
        KeyAction::Release(released) => {
            list.release_held(now, |item| item.is_ended_by(&released));
            return false;
        }
        KeyAction::ReleaseModifierOnly => {
            list.release_held(now, Item::is_modifier_only);
            return false;
        }
        KeyAction::Tap(stroke) => {
            // 修飾キー単独の項目は最も新しいので、消してから足すと置き換えと同じ並びで、押し出しも起きない
            // （KEY-R-8, KEY-R-23, KEY-INV-14）。押した時刻に離すので秒数は添わない（KEY-R-11）
            list.remove_held(Item::is_modifier_only);
            list.push_released(Item::key(stroke, now), now);
        }
    }
    true
}

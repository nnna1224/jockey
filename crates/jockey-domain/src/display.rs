//! 表示列：F1 の項目と F2 のラベルを古い順に並べ、上限で押し出し、時間で消す
//! （KEY-R-12, KEY-R-13, MOU-R-4, MOU-R-15, OV-R-3, OV-R-9）。

use alloc::collections::VecDeque;
use core::num::NonZeroUsize;

use crate::shared::{Millis, Span};

/// フェード中に描き直す間隔（約 60 fps。APR-R-15 の滑らかさのための判断）。
const FADE_FRAME: Span = Span::from_ms(16);

/// 表示時間とフェードの長さ（OV-R-4）。
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    display: Span,
    fade: Span,
}

impl Timing {
    pub const fn new(display: Span, fade: Span) -> Self {
        Self { display, fade }
    }
}

/// 項目の状態。押下中は消え始めず、離した時刻から数える（OV-R-3、KEY-INV-10）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Held,
    Released(Millis),
}

#[derive(Debug)]
struct Entry<T> {
    item: T,
    phase: Phase,
}

/// 見えている 1 項目。`released_at` は押下中なら `None`（長押しの秒数を止める時刻。KEY-R-11）。
#[derive(Debug)]
pub struct Visible<'a, T> {
    pub item: &'a T,
    /// 1.0〜0.0（OV-R-3, OV-R-4）。
    pub opacity: f32,
    pub released_at: Option<Millis>,
}

/// 表示列。項目数は常に上限以下（KEY-INV-1、MOU-INV-10）。
#[derive(Debug)]
pub struct DisplayList<T> {
    entries: VecDeque<Entry<T>>,
    capacity: NonZeroUsize,
    timing: Timing,
}

impl<T> DisplayList<T> {
    pub fn new(capacity: NonZeroUsize, timing: Timing) -> Self {
        Self {
            entries: VecDeque::with_capacity(capacity.get()),
            capacity,
            timing,
        }
    }

    /// 押下中の項目を最も新しい位置に足す（KEY-R-1, MOU-R-4）。
    pub fn push_held(&mut self, item: T, now: Millis) {
        self.push(
            Entry {
                item,
                phase: Phase::Held,
            },
            now,
        );
    }

    /// 押下状態を持たない項目（ホイール）を、表示時間を数え始めた状態で足す（MOU-R-11）。
    pub fn push_released(&mut self, item: T, now: Millis) {
        self.push(
            Entry {
                item,
                phase: Phase::Released(now),
            },
            now,
        );
    }

    /// 消え終えた項目を取り除いてから、上限なら最も古い項目を押し出して足す（KEY-R-13, MOU-R-15）。
    fn push(&mut self, entry: Entry<T>, now: Millis) {
        self.prune(now);
        if self.entries.len() == self.capacity.get() {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    /// 押下中で `is_target` に当たる項目を離した状態にする（KEY-R-12, MOU-R-4）。
    pub fn release_held(&mut self, now: Millis, is_target: impl Fn(&T) -> bool) {
        self.held_mut(is_target)
            .for_each(|entry| entry.phase = Phase::Released(now));
    }

    /// 押下中で `is_target` に当たる項目の中身を置き換える。位置と状態は変えない（KEY-R-8, KEY-R-9）。
    pub fn replace_held(&mut self, is_target: impl Fn(&T) -> bool, item: T) {
        if let Some(entry) = self.held_mut(is_target).next() {
            entry.item = item;
        }
    }

    /// 押下中で `is_target` に当たる項目を消す（KEY-R-10）。
    pub fn remove_held(&mut self, is_target: impl Fn(&T) -> bool) {
        self.entries
            .retain(|entry| !(entry.phase == Phase::Held && is_target(&entry.item)));
    }

    /// 押下中で `is_target` に当たる最も新しい項目を消す（KEY-R-21 のまとめる先）。
    pub fn remove_newest_held(&mut self, is_target: impl Fn(&T) -> bool) {
        if let Some(at) = self
            .entries
            .iter()
            .rposition(|entry| entry.phase == Phase::Held && is_target(&entry.item))
        {
            self.entries.remove(at);
        }
    }

    /// 押下中の項目を古い順に返す（KEY-R-21, KEY-R-22）。
    pub fn held(&self) -> impl Iterator<Item = &T> {
        self.entries
            .iter()
            .filter(|entry| entry.phase == Phase::Held)
            .map(|entry| &entry.item)
    }

    /// `is_target` に当たる最も新しい項目の中身を置き換えて押下中に戻す。位置は変えない。
    /// 当たる項目がなければ `item` を返す（MOU-R-16 のダブルクリックへの置き換え）。
    pub fn rehold_newest(
        &mut self,
        is_target: impl Fn(&T) -> bool,
        item: T,
        now: Millis,
    ) -> Option<T> {
        self.prune(now);
        match self
            .entries
            .iter_mut()
            .rev()
            .find(|entry| is_target(&entry.item))
        {
            Some(entry) => {
                *entry = Entry {
                    item,
                    phase: Phase::Held,
                };
                None
            }
            None => Some(item),
        }
    }

    /// 消え終えた項目を取り除く。内容をメモリに残さない（KEY-R-17）。
    pub fn prune(&mut self, now: Millis) {
        let timing = self.timing;
        self.entries
            .retain(|entry| opacity(timing, entry.phase, now) > 0.0);
    }

    /// すべての項目を捨てる（OV-R-2）。
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// 見えている項目を古い順に返す。
    pub fn visible(&self, now: Millis) -> impl Iterator<Item = Visible<'_, T>> {
        self.entries
            .iter()
            .map(move |entry| Visible {
                item: &entry.item,
                opacity: opacity(self.timing, entry.phase, now),
                released_at: match entry.phase {
                    Phase::Held => None,
                    Phase::Released(at) => Some(at),
                },
            })
            .filter(|visible| visible.opacity > 0.0)
    }

    /// 次に見た目が変わる時刻。押下中の項目しかないか空なら `None`（NFR-2、構成 7 節）。
    pub fn next_deadline(&self, now: Millis) -> Option<Millis> {
        let Timing { display, fade } = self.timing;
        self.entries
            .iter()
            .filter_map(|entry| match entry.phase {
                Phase::Held => None,
                Phase::Released(at) => Some(if now < at + display {
                    at + display
                } else {
                    (now + FADE_FRAME).min(at + display + fade)
                }),
            })
            .min()
    }

    fn held_mut(&mut self, is_target: impl Fn(&T) -> bool) -> impl Iterator<Item = &mut Entry<T>> {
        self.entries
            .iter_mut()
            .filter(move |entry| entry.phase == Phase::Held && is_target(&entry.item))
    }
}

/// 表示時間の間は 1.0、フェードの間は 1.0 から 0.0 へ下がり、終われば 0.0（OV-R-3, OV-R-4）。
fn opacity(Timing { display, fade }: Timing, phase: Phase, now: Millis) -> f32 {
    let Phase::Released(at) = phase else {
        return 1.0;
    };
    let elapsed = now.since(at);
    if elapsed < display {
        1.0
    } else if elapsed >= display + fade {
        0.0
    } else {
        1.0 - (elapsed.as_ms() - display.as_ms()) as f32 / fade.as_ms() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMING: Timing = Timing::new(Span::from_ms(2000), Span::from_ms(300));

    fn list(capacity: usize) -> DisplayList<char> {
        DisplayList::new(NonZeroUsize::new(capacity).unwrap(), TIMING)
    }

    fn at(ms: u64) -> Millis {
        Millis::from_ms(ms)
    }

    fn shown(list: &DisplayList<char>, now: u64) -> alloc::vec::Vec<(char, f32)> {
        list.visible(at(now))
            .map(|visible| (*visible.item, visible.opacity))
            .collect()
    }

    #[test]
    fn ov_r_3_held_item_never_fades() {
        let mut list = list(5);
        list.push_held('a', at(0));
        assert_eq!(shown(&list, 1_000_000), [('a', 1.0)]);
        assert_eq!(list.next_deadline(at(0)), None);
    }

    #[test]
    fn ov_r_4_fades_linearly_after_display_time_from_release() {
        let mut list = list(5);
        list.push_held('a', at(0));
        list.release_held(at(1000), |_| true);
        assert_eq!(shown(&list, 2999), [('a', 1.0)]);
        assert_eq!(shown(&list, 3000), [('a', 1.0)]);
        assert_eq!(shown(&list, 3150), [('a', 0.5)]);
        assert_eq!(shown(&list, 3300), []);
    }

    #[test]
    fn nfr_2_deadline_is_display_end_then_fade_frames_then_none() {
        let mut list = list(5);
        list.push_released('a', at(0));
        assert_eq!(list.next_deadline(at(10)), Some(at(2000)));
        assert_eq!(list.next_deadline(at(2000)), Some(at(2016)));
        assert_eq!(list.next_deadline(at(2290)), Some(at(2300)));
        list.prune(at(2300));
        assert_eq!(list.next_deadline(at(2300)), None);
    }

    #[test]
    fn key_r_13_push_evicts_oldest_even_if_held() {
        let mut list = list(2);
        list.push_held('a', at(0));
        list.push_released('b', at(0));
        list.push_released('c', at(0));
        assert_eq!(shown(&list, 0), [('b', 1.0), ('c', 1.0)]);
    }

    #[test]
    fn key_inv_1_expired_items_do_not_count_against_capacity() {
        let mut list = list(2);
        list.push_held('a', at(0));
        list.push_released('b', at(0));
        list.push_released('c', at(5000));
        assert_eq!(shown(&list, 5000), [('a', 1.0), ('c', 1.0)]);
    }

    // KEY-R-8, KEY-R-10：修飾キー単独の項目の置き換え・取り除きは押下中の項目にだけ効く
    #[test]
    fn key_r_8_key_r_10_replace_and_remove_touch_only_held_items() {
        let mut list = list(5);
        list.push_released('a', at(0));
        list.push_held('a', at(0));
        list.replace_held(|c| *c == 'a', 'b');
        assert_eq!(shown(&list, 0), [('a', 1.0), ('b', 1.0)]);
        list.remove_held(|_| true);
        assert_eq!(shown(&list, 0), [('a', 1.0)]);
    }

    #[test]
    fn key_r_21_remove_newest_held_and_held_skip_released_items() {
        let mut list = list(5);
        list.push_held('a', at(0));
        list.push_held('a', at(0));
        list.push_released('a', at(0));
        list.remove_newest_held(|c| *c == 'a');
        assert_eq!(shown(&list, 0), [('a', 1.0), ('a', 1.0)]);
        assert_eq!(list.held().count(), 1);
    }

    // MOU-R-16：2 回目の押下は 1 回目のラベルをその場で置き換えて押下中に戻す
    #[test]
    fn mou_r_16_rehold_newest_replaces_in_place_and_holds_again() {
        let mut list = list(5);
        list.push_released('a', at(0));
        list.push_released('a', at(0));
        list.push_released('b', at(0));
        assert_eq!(list.rehold_newest(|c| *c == 'a', 'A', at(2100)), None);
        assert_eq!(shown(&list, 2150)[1..], [('A', 1.0), ('b', 0.5)]);
        assert_eq!(list.rehold_newest(|c| *c == 'x', 'X', at(2150)), Some('X'));
    }

    // MOU-R-16（例外）：1 回目のラベルが消えていれば置き換えず、新しいラベルとして返す
    #[test]
    fn mou_r_16_rehold_newest_ignores_items_already_gone() {
        let mut list = list(5);
        list.push_released('a', at(0));
        assert_eq!(list.rehold_newest(|_| true, 'A', at(2300)), Some('A'));
    }

    #[test]
    fn ov_r_2_clear_removes_everything() {
        let mut list = list(5);
        list.push_held('a', at(0));
        list.clear();
        assert_eq!(shown(&list, 0), []);
    }
}

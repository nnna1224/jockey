//! 表示列の中身（構成 5.2）。F1 の項目と F2 のラベルを同じ列に並べる（KEY-R-13, MOU-R-14）。

use alloc::string::String;
use jockey_domain::key::{self, KeyStroke, Released};
use jockey_domain::mouse::{self, MouseButton, MouseLabel};
use jockey_domain::shared::{HoldSeconds, Millis, Span};

/// 長押しとみなすまでの時間（OV-R-5。Q-6 で 1.0 秒に決定。R1 の固定値）。秒数を添え始める時間で、同時押しを
/// まとめる条件と残ったキーを項目にするまでの時間にも使う（KEY-R-11, KEY-R-21, KEY-R-22、Q-KEY-19 の暫定）。
pub(crate) const HOLD_THRESHOLD: Span = Span::from_ms(1000);

#[derive(Debug)]
pub(crate) enum Item {
    /// `pressed_at` は長押しの秒数を数える起点（KEY-R-11）。
    Key {
        stroke: KeyStroke,
        pressed_at: Millis,
    },
    Mouse(MouseLabel),
}

impl Item {
    pub(crate) fn key(stroke: KeyStroke, pressed_at: Millis) -> Self {
        Item::Key { stroke, pressed_at }
    }

    /// 表記。`hold` は長押しの秒数で、`hold_start` が `Some` の項目にだけ渡す。
    pub(crate) fn text(&self, hold: Option<HoldSeconds>) -> String {
        match self {
            Item::Key { stroke, .. } => key::label(stroke, hold),
            Item::Mouse(label) => mouse::label_text(label),
        }
    }

    /// F1 の項目なら、長押しの秒数を数える起点（KEY-R-11、KEY-INV-15。修飾キー単独を含む：Q-KEY-13）。
    pub(crate) fn hold_start(&self) -> Option<Millis> {
        match self {
            Item::Key { pressed_at, .. } => Some(*pressed_at),
            Item::Mouse(_) => None,
        }
    }

    pub(crate) fn stroke(&self) -> Option<&KeyStroke> {
        match self {
            Item::Key { stroke, .. } => Some(stroke),
            Item::Mouse(_) => None,
        }
    }

    /// 通常キーを含み、起点からしきい値が経った F1 の項目か。押下中の項目に使う（KEY-R-21 のまとめる先）。
    pub(crate) fn is_long_held_keys(&self, now: Millis) -> bool {
        matches!(self, Item::Key { stroke, pressed_at }
            if !stroke.is_modifier_only() && now.since(*pressed_at) >= HOLD_THRESHOLD)
    }

    pub(crate) fn is_ended_by(&self, released: &Released) -> bool {
        self.stroke().is_some_and(|stroke| released.ends(stroke))
    }

    pub(crate) fn is_modifier_only(&self) -> bool {
        self.stroke().is_some_and(KeyStroke::is_modifier_only)
    }

    pub(crate) fn is_label_of(&self, button: MouseButton) -> bool {
        matches!(self, Item::Mouse(label) if label.button() == Some(button))
    }
}

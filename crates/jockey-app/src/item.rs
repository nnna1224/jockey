//! 表示列の中身（構成 5.2）。F1 の項目と F2 のラベルを同じ列に並べる（KEY-R-13, MOU-R-14）。

use alloc::string::String;
use jockey_domain::key::{self, KeyStroke, MainKey};
use jockey_domain::mouse::{self, MouseButton, MouseLabel};
use jockey_domain::shared::{HoldSeconds, Millis};

#[derive(Debug)]
pub(crate) enum Item {
    /// `pressed_at` は長押しの秒数を数え始める時刻（KEY-R-11）。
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

    /// 長押しの秒数を数える項目なら、数え始める時刻（KEY-R-11、KEY-INV-15）。
    pub(crate) fn hold_start(&self) -> Option<Millis> {
        match self {
            Item::Key { stroke, pressed_at } if stroke.counts_hold() => Some(*pressed_at),
            _ => None,
        }
    }

    pub(crate) fn is_key_item_of(&self, key: MainKey) -> bool {
        matches!(self, Item::Key { stroke, .. } if stroke.main_key() == Some(key))
    }

    pub(crate) fn is_modifier_only(&self) -> bool {
        matches!(self, Item::Key { stroke, .. } if stroke.is_modifier_only())
    }

    pub(crate) fn is_label_of(&self, button: MouseButton) -> bool {
        matches!(self, Item::Mouse(label) if label.button() == Some(button))
    }
}

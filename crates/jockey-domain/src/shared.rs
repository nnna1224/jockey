//! 機能どうしが共有する土台：時刻と修飾キー。

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Add;

/// 単調に増える時刻（ms）。Shell が OS の時刻から作る（OV-R-3、構成 5.1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Millis(u64);

impl Millis {
    pub const fn from_ms(ms: u64) -> Self {
        Self(ms)
    }

    pub const fn as_ms(self) -> u64 {
        self.0
    }

    /// `earlier` からの経過。巻き戻っていたら 0。
    pub const fn since(self, earlier: Millis) -> Span {
        Span(self.0.saturating_sub(earlier.0))
    }
}

/// 時間の長さ（ms）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span(u64);

impl Span {
    pub const fn from_ms(ms: u64) -> Self {
        Self(ms)
    }

    pub const fn as_ms(self) -> u64 {
        self.0
    }
}

impl Add<Span> for Millis {
    type Output = Millis;

    fn add(self, span: Span) -> Millis {
        Millis(self.0.saturating_add(span.0))
    }
}

impl Add for Span {
    type Output = Span;

    fn add(self, other: Span) -> Span {
        Span(self.0.saturating_add(other.0))
    }
}

/// 修飾キー。左右を区別しない（KEY-R-19）。宣言の順が表記の並び（KEY-R-5）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Win,
}

impl Modifier {
    const IN_ORDER: [Modifier; 4] = [
        Modifier::Ctrl,
        Modifier::Shift,
        Modifier::Alt,
        Modifier::Win,
    ];

    const fn bit(self) -> u8 {
        1 << self as u8
    }

    const fn name(self) -> &'static str {
        match self {
            Modifier::Ctrl => "Ctrl",
            Modifier::Shift => "Shift",
            Modifier::Alt => "Alt",
            Modifier::Win => "Win",
        }
    }
}

/// 修飾キーの集合。同じ修飾キーは重複しない（KEY-INV-2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModifierSet(u8);

impl ModifierSet {
    pub const EMPTY: ModifierSet = ModifierSet(0);

    pub const fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | modifier.bit())
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn names(self) -> impl Iterator<Item = &'static str> {
        Modifier::IN_ORDER
            .into_iter()
            .filter(move |m| self.0 & m.bit() != 0)
            .map(Modifier::name)
    }
}

impl FromIterator<Modifier> for ModifierSet {
    fn from_iter<I: IntoIterator<Item = Modifier>>(modifiers: I) -> Self {
        modifiers.into_iter().fold(Self::EMPTY, Self::with)
    }
}

/// 修飾キーを Ctrl → Shift → Alt → Win の順に「 + 」でつなぎ、最後に `last` を足す
/// （KEY-R-5、KEY-R-19。F2 も同じ表記に従う：MOU-R-5）。
pub(crate) fn combo_label(modifiers: ModifierSet, last: Option<&str>) -> String {
    let mut parts: Vec<&str> = modifiers.names().collect();
    parts.extend(last);
    parts.join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_r_5_modifiers_are_ordered_regardless_of_insertion() {
        let set: ModifierSet = [
            Modifier::Win,
            Modifier::Alt,
            Modifier::Shift,
            Modifier::Ctrl,
        ]
        .into_iter()
        .collect();
        assert_eq!(combo_label(set, Some("A")), "Ctrl + Shift + Alt + Win + A");
    }

    #[test]
    fn key_inv_2_same_modifier_is_not_duplicated() {
        let set = ModifierSet::EMPTY.with(Modifier::Ctrl).with(Modifier::Ctrl);
        assert_eq!(combo_label(set, None), "Ctrl");
    }
}

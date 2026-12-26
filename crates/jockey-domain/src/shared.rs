//! 機能どうしが共有する土台：時刻、長押しの秒数、表示停止、修飾キー。

use alloc::format;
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

/// 長押しの秒数の刻み（ms）。表記は小数 1 桁（Q-6 の暫定）。
const HOLD_STEP_MS: u64 = 100;

/// 長押しで項目に添える秒数。0.1 秒未満は切り捨てる（OV-R-5、Q-6 の暫定）。`hold_seconds` でだけ作る。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoldSeconds(u64);

impl HoldSeconds {
    /// 「1.2秒」の表記（Q-6 の暫定）。
    pub fn text(self) -> String {
        format!("{}.{}秒", self.0 / 10, self.0 % 10)
    }
}

/// 押した時刻から、押下中は `now` まで、離した後は離した時刻までの経過。
/// しきい値に届かなければ `None`（OV-R-5、KEY-R-11、KEY-INV-15）。
pub fn hold_seconds(
    pressed_at: Millis,
    released_at: Option<Millis>,
    now: Millis,
    threshold: Span,
) -> Option<HoldSeconds> {
    let held = released_at.unwrap_or(now).since(pressed_at);
    (held >= threshold).then_some(HoldSeconds(held.0 / HOLD_STEP_MS))
}

/// 押下中の項目の秒数の表記が次に変わる時刻：しきい値、その後は 0.1 秒の刻み（構成 7 節）。
pub fn next_hold_change(pressed_at: Millis, now: Millis, threshold: Span) -> Millis {
    let held = now.since(pressed_at).0;
    let next = if held < threshold.0 {
        threshold.0
    } else {
        (held / HOLD_STEP_MS + 1) * HOLD_STEP_MS
    };
    pressed_at + Span(next)
}

/// 表示停止（OV-R-1）。R1 は F3 の一時停止だけで決まる（F6 の非表示との合成は Q-3・R3）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StopState {
    paused: bool,
}

impl StopState {
    pub const fn new(paused: bool) -> Self {
        Self { paused }
    }

    pub const fn is_stopped(self) -> bool {
        self.paused
    }
}

/// 表示停止の前後の比較（構成 5.2 の `stop_flow`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopTransition {
    /// 表示停止に入った（OV-R-2）。
    Enter,
    /// 表示停止を抜けた（OV-R-7）。
    Leave,
    Unchanged,
}

pub fn transition(old: StopState, new: StopState) -> StopTransition {
    match (old.is_stopped(), new.is_stopped()) {
        (false, true) => StopTransition::Enter,
        (true, false) => StopTransition::Leave,
        _ => StopTransition::Unchanged,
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

    pub(crate) const fn contains(self, modifier: Modifier) -> bool {
        self.0 & modifier.bit() != 0
    }

    pub(crate) const fn without(self, modifier: Modifier) -> Self {
        Self(self.0 & !modifier.bit())
    }

    pub(crate) const fn intersects(self, other: ModifierSet) -> bool {
        self.0 & other.0 != 0
    }

    fn names(self) -> impl Iterator<Item = &'static str> {
        Modifier::IN_ORDER
            .into_iter()
            .filter(move |m| self.contains(*m))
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

    const THRESHOLD: Span = Span::from_ms(1000);

    fn seconds(pressed: u64, released: Option<u64>, now: u64) -> Option<String> {
        hold_seconds(
            Millis(pressed),
            released.map(Millis),
            Millis(now),
            THRESHOLD,
        )
        .map(HoldSeconds::text)
    }

    #[test]
    fn ov_r_5_hold_seconds_start_at_threshold_and_count_up_in_tenths() {
        assert_eq!(seconds(1000, None, 1999), None);
        assert_eq!(seconds(1000, None, 2000).as_deref(), Some("1.0秒"));
        assert_eq!(seconds(1000, None, 2299).as_deref(), Some("1.2秒"));
        assert_eq!(seconds(1000, None, 12_000).as_deref(), Some("11.0秒"));
    }

    #[test]
    fn ov_r_5_hold_seconds_stop_at_release() {
        assert_eq!(seconds(0, Some(1200), 9000).as_deref(), Some("1.2秒"));
        assert_eq!(seconds(0, Some(300), 9000), None);
    }

    // OV-R-5：秒数が次に変わる時刻は、しきい値、その後は 0.1 秒ごと
    #[test]
    fn ov_r_5_next_hold_change_is_threshold_then_each_tenth() {
        let next = |now| next_hold_change(Millis(1000), Millis(now), THRESHOLD).0;
        assert_eq!(next(1000), 2000);
        assert_eq!(next(1999), 2000);
        assert_eq!(next(2000), 2100);
        assert_eq!(next(2150), 2200);
    }

    #[test]
    fn ov_r_1_transition_compares_stop_states() {
        let (shown, paused) = (StopState::new(false), StopState::new(true));
        assert_eq!(transition(shown, paused), StopTransition::Enter);
        assert_eq!(transition(paused, shown), StopTransition::Leave);
        assert_eq!(transition(paused, paused), StopTransition::Unchanged);
        assert_eq!(transition(shown, shown), StopTransition::Unchanged);
    }

    #[test]
    fn key_inv_2_same_modifier_is_not_duplicated() {
        let set = ModifierSet::EMPTY.with(Modifier::Ctrl).with(Modifier::Ctrl);
        assert_eq!(combo_label(set, None), "Ctrl");
    }
}

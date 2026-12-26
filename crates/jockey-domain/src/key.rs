//! F1 キー入力の表示：押下の認識と表記（key-display.md）。

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::shared::{HoldSeconds, Modifier, ModifierSet, combo_label};

/// 左右の修飾キーを物理キーとして見分ける（KEY-R-19 の「左右どちらかを押していれば押されている」のため）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Left,
    Right,
}

/// 物理的なキー 1 つ。修飾キーと通常キーに分かれる。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Modifier(Modifier, Side),
    Main(MainKey),
}

/// 修飾キー以外のキー。`Character` が文字キー（英字・数字・記号）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MainKey {
    Character(KeyCap),
    Function(FunctionKey),
    Named(NamedKey),
}

impl MainKey {
    /// 文字キー。`cap` はキーの名前に使う文字で、英字は大文字にそろえる（KEY-R-2「英字のキー名は大文字」）。
    pub fn character(cap: char) -> Self {
        Self::Character(KeyCap(cap.to_ascii_uppercase()))
    }

    fn name(self) -> String {
        match self {
            MainKey::Character(KeyCap(cap)) => cap.to_string(),
            MainKey::Function(FunctionKey(n)) => alloc::format!("F{n}"),
            MainKey::Named(named) => named.name().to_string(),
        }
    }
}

/// 文字キーの名前（英字は大文字）。`MainKey::character` でだけ作る。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyCap(char);

/// F1〜F24。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FunctionKey(u8);

impl FunctionKey {
    pub fn new(number: u8) -> Option<Self> {
        (1..=24).contains(&number).then_some(Self(number))
    }
}

/// 名前で表すキー（F1〜F24 を除く。KEY-R-1, KEY-R-14）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NamedKey {
    Enter,
    Space,
    Tab,
    Escape,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    ArrowLeft,
    ArrowUp,
    ArrowRight,
    ArrowDown,
    CapsLock,
    NumLock,
    ScrollLock,
    PrintScreen,
    Pause,
    ContextMenu,
    HankakuZenkaku,
    Henkan,
    Muhenkan,
    KatakanaHiragana,
}

impl NamedKey {
    fn name(self) -> &'static str {
        match self {
            NamedKey::Enter => "Enter",
            NamedKey::Space => "Space",
            NamedKey::Tab => "Tab",
            NamedKey::Escape => "Esc",
            NamedKey::Backspace => "Backspace",
            NamedKey::Delete => "Delete",
            NamedKey::Insert => "Insert",
            NamedKey::Home => "Home",
            NamedKey::End => "End",
            NamedKey::PageUp => "PageUp",
            NamedKey::PageDown => "PageDown",
            NamedKey::ArrowLeft => "←",
            NamedKey::ArrowUp => "↑",
            NamedKey::ArrowRight => "→",
            NamedKey::ArrowDown => "↓",
            NamedKey::CapsLock => "Caps Lock",
            NamedKey::NumLock => "Num Lock",
            NamedKey::ScrollLock => "Scroll Lock",
            NamedKey::PrintScreen => "PrintScreen",
            NamedKey::Pause => "Pause",
            NamedKey::ContextMenu => "Menu",
            NamedKey::HankakuZenkaku => "半角/全角",
            NamedKey::Henkan => "変換",
            NamedKey::Muhenkan => "無変換",
            NamedKey::KatakanaHiragana => "カタカナ/ひらがな",
        }
    }
}

/// 1 回のキー入力。押下だけが入力される文字 `ch` を持つ（KEY-R-2, KEY-INV-16。`ch` は Shell が求める）。
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    key: Key,
    edge: Edge,
}

#[derive(Clone, Copy, Debug)]
enum Edge {
    Down { ch: Option<char> },
    Up,
}

impl KeyEvent {
    pub fn down(key: Key, ch: Option<char>) -> Self {
        Self {
            key,
            edge: Edge::Down { ch },
        }
    }

    pub fn up(key: Key) -> Self {
        Self {
            key,
            edge: Edge::Up,
        }
    }
}

/// OS 上でいま押されているキーの一覧（OV-R-7。Shell の入力スレッドが作る）。
#[derive(Debug)]
pub struct PressedKeys(BTreeSet<Key>);

impl FromIterator<Key> for PressedKeys {
    fn from_iter<I: IntoIterator<Item = Key>>(keys: I) -> Self {
        Self(keys.into_iter().collect())
    }
}

/// 表示の単位。`recognize` でだけ作るので KEY-INV-3 を破る値はない。
#[derive(Debug)]
pub struct KeyStroke(Stroke);

#[derive(Debug)]
enum Stroke {
    /// キー名で表す（修飾キーなしの名前のキーもここ）。
    Combo(ModifierSet, MainKey),
    /// 空でない修飾キーの集合。
    ModifierOnly(ModifierSet),
    /// 入力される文字。離したときに項目を探すため、キーも持つ。
    Char(char, MainKey),
}

impl KeyStroke {
    /// 修飾キーなし、または Shift だけを伴う文字キーは入力される文字、それ以外はキー名
    /// （KEY-R-2, KEY-R-4, KEY-INV-3）。文字が決まらないキーはキー名（Q-KEY-11 の暫定）。
    fn new(modifiers: ModifierSet, key: MainKey, ch: Option<char>) -> Self {
        let types_char =
            modifiers.is_empty() || modifiers == ModifierSet::EMPTY.with(Modifier::Shift);
        Self(match (key, ch) {
            (MainKey::Character(_), Some(ch)) if types_char => Stroke::Char(ch, key),
            _ => Stroke::Combo(modifiers, key),
        })
    }

    /// 通常キーを含む項目なら、その通常キー。
    pub fn main_key(&self) -> Option<MainKey> {
        match self.0 {
            Stroke::Combo(_, key) | Stroke::Char(_, key) => Some(key),
            Stroke::ModifierOnly(_) => None,
        }
    }

    pub fn is_modifier_only(&self) -> bool {
        matches!(self.0, Stroke::ModifierOnly(_))
    }

    /// 長押しの秒数を添える項目か。通常キーを含む項目だけ（KEY-INV-15。修飾キー単独は Q-KEY-13 の暫定で添えない）。
    pub fn counts_hold(&self) -> bool {
        !self.is_modifier_only()
    }
}

/// 項目の表記。長押しの秒数は項目の後ろに添える（「→ 1.2秒」。KEY-R-1, KEY-R-2, KEY-R-4, KEY-R-5,
/// KEY-R-11, KEY-R-14, KEY-R-19, KEY-INV-4）。秒数を添えるかは呼ぶ側が `KeyStroke::counts_hold` で決める。
pub fn label(stroke: &KeyStroke, hold: Option<HoldSeconds>) -> String {
    let base = match stroke.0 {
        Stroke::Char(ch, _) => ch.to_string(),
        Stroke::ModifierOnly(modifiers) => combo_label(modifiers, None),
        Stroke::Combo(modifiers, key) => combo_label(modifiers, Some(&key.name())),
    };
    match hold {
        Some(hold) => format!("{base} {}", hold.text()),
        None => base,
    }
}

/// `recognize` が表示列に求める変化。
#[derive(Debug)]
pub enum KeyAction {
    /// 押下中の項目を足す（KEY-R-1, KEY-R-4, KEY-R-8）。
    Add(KeyStroke),
    /// 押下中の修飾キー単独の項目を置き換える（KEY-R-8, KEY-R-9）。
    Replace(KeyStroke),
    /// その通常キーの項目を離す（KEY-R-12）。
    Release(MainKey),
    /// 修飾キー単独の項目を離す（KEY-R-12）。
    ReleaseModifierOnly,
}

/// 修飾キーの押下の追跡（key-display.md の状態遷移）。
#[derive(Debug, Default)]
enum Tracker {
    #[default]
    Idle,
    /// `held` ⊆ `pressed`（KEY-INV-8）。
    ModOnly {
        held: BTreeSet<(Modifier, Side)>,
        pressed: ModifierSet,
    },
    Combined {
        held: BTreeSet<(Modifier, Side)>,
    },
}

/// F1 の状態：修飾キーの追跡、押下中の通常キー、押下を受け取っていないキー。
#[derive(Debug, Default)]
pub struct KeyState {
    tracker: Tracker,
    held_keys: BTreeSet<MainKey>,
    suppressed: BTreeSet<Key>,
}

impl KeyState {
    /// キー入力を認識する（KEY-R-2, KEY-R-4〜KEY-R-9, KEY-R-12, KEY-R-18, KEY-R-19）。
    pub fn recognize(&mut self, event: KeyEvent) -> Option<KeyAction> {
        match event.edge {
            Edge::Down { ch } => self.press(event.key, ch),
            Edge::Up => self.release(event.key),
        }
    }

    /// マウス操作がラベルを作る瞬間に呼ぶ。修飾キー単独の項目を消すべきなら `true`（KEY-R-10）。
    pub fn on_mouse(&mut self) -> bool {
        self.combine()
    }

    /// 押下を受け取って追跡している修飾キー（KEY-R-10, KEY-INV-9）。
    pub fn held_modifiers(&self) -> ModifierSet {
        match &self.tracker {
            Tracker::Idle => ModifierSet::EMPTY,
            Tracker::ModOnly { held, .. } | Tracker::Combined { held } => {
                held.iter().map(|(modifier, _)| *modifier).collect()
            }
        }
    }

    /// 追跡を OS 上の押下の一覧に合わせる（OV-R-7、ADR-0006 の 5）。追跡していて一覧にないキーは
    /// 離したとみなし、その離しの `KeyAction` を返す。一覧にあって追跡していないキーは、離すまで
    /// 使わないキーにする（KEY-R-18、KEY-INV-6、KEY-INV-11）。追跡していて一覧にあるキーはそのまま。
    pub fn resync(&mut self, pressed: &PressedKeys) -> Vec<KeyAction> {
        let tracked: BTreeSet<Key> = self.tracked().collect();
        self.suppressed = pressed.0.difference(&tracked).copied().collect();
        // 追跡しているキーは使わないキーに入らない（`press` が入れない）ので、`release` は離しとして扱う
        tracked
            .difference(&pressed.0)
            .filter_map(|&key| self.release(key))
            .collect()
    }

    /// 表示停止に入ったとき、追跡をすべて捨てる（KEY-R-15、KEY-INV-11）。
    pub fn stop(&mut self) {
        *self = Self::default();
    }

    /// 押下を受け取って追跡しているキー（修飾キーと通常キー）。
    fn tracked(&self) -> impl Iterator<Item = Key> + '_ {
        let modifiers = match &self.tracker {
            Tracker::Idle => None,
            Tracker::ModOnly { held, .. } | Tracker::Combined { held } => Some(held),
        };
        modifiers
            .into_iter()
            .flatten()
            .map(|&(modifier, side)| Key::Modifier(modifier, side))
            .chain(self.held_keys.iter().map(|&key| Key::Main(key)))
    }

    fn press(&mut self, key: Key, ch: Option<char>) -> Option<KeyAction> {
        if self.suppressed.contains(&key) {
            return None; // KEY-INV-6
        }
        match key {
            Key::Modifier(modifier, side) => self.press_modifier(modifier, side),
            Key::Main(main) => self.press_main(main, ch),
        }
    }

    fn press_modifier(&mut self, modifier: Modifier, side: Side) -> Option<KeyAction> {
        match &mut self.tracker {
            Tracker::Idle => {
                let pressed = ModifierSet::EMPTY.with(modifier);
                self.tracker = Tracker::ModOnly {
                    held: BTreeSet::from([(modifier, side)]),
                    pressed,
                };
                Some(KeyAction::Add(KeyStroke(Stroke::ModifierOnly(pressed))))
            }
            Tracker::ModOnly { held, pressed } => {
                // オートリピートと、すでに押している修飾キーの反対側は表記を変えない（KEY-INV-5, KEY-R-19）
                let grown = pressed.with(modifier);
                if !held.insert((modifier, side)) || grown == *pressed {
                    return None;
                }
                *pressed = grown;
                Some(KeyAction::Replace(KeyStroke(Stroke::ModifierOnly(grown))))
            }
            Tracker::Combined { held } => {
                held.insert((modifier, side)); // KEY-R-7
                None
            }
        }
    }

    fn press_main(&mut self, key: MainKey, ch: Option<char>) -> Option<KeyAction> {
        if !self.held_keys.insert(key) {
            return None; // オートリピート（KEY-INV-5）
        }
        let stroke = KeyStroke::new(self.held_modifiers(), key, ch);
        Some(if self.combine() {
            KeyAction::Replace(stroke)
        } else {
            KeyAction::Add(stroke)
        })
    }

    fn release(&mut self, key: Key) -> Option<KeyAction> {
        if self.suppressed.remove(&key) {
            return None; // KEY-INV-6
        }
        match key {
            Key::Main(main) => self
                .held_keys
                .remove(&main)
                .then_some(KeyAction::Release(main)),
            Key::Modifier(modifier, side) => self.release_modifier(modifier, side),
        }
    }

    /// すべての修飾キーを離したら待機に戻る。単独の項目を出していたときだけ離す（KEY-R-7, KEY-R-9, KEY-INV-7）。
    fn release_modifier(&mut self, modifier: Modifier, side: Side) -> Option<KeyAction> {
        let (Tracker::ModOnly { held, .. } | Tracker::Combined { held }) = &mut self.tracker else {
            return None;
        };
        if !held.remove(&(modifier, side)) || !held.is_empty() {
            return None;
        }
        let was_modifier_only = matches!(self.tracker, Tracker::ModOnly { .. });
        self.tracker = Tracker::Idle;
        was_modifier_only.then_some(KeyAction::ReleaseModifierOnly)
    }

    /// 修飾キーのみ押下中なら組み合わせ済みに移り `true` を返す（KEY-R-8, KEY-R-10）。
    fn combine(&mut self) -> bool {
        match core::mem::take(&mut self.tracker) {
            Tracker::ModOnly { held, .. } => {
                self.tracker = Tracker::Combined { held };
                true
            }
            other => {
                self.tracker = other;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q_key_11_character_key_without_char_uses_key_name() {
        let key = MainKey::character('^');
        let shift = ModifierSet::EMPTY.with(Modifier::Shift);
        assert_eq!(
            label(&KeyStroke::new(ModifierSet::EMPTY, key, None), None),
            "^"
        );
        assert_eq!(label(&KeyStroke::new(shift, key, None), None), "Shift + ^");
    }

    #[test]
    fn key_r_2_letter_key_name_is_uppercase() {
        let ctrl = ModifierSet::EMPTY.with(Modifier::Ctrl);
        assert_eq!(
            label(
                &KeyStroke::new(ctrl, MainKey::character('c'), Some('c')),
                None
            ),
            "Ctrl + C"
        );
    }

    #[test]
    fn function_keys_are_f1_to_f24() {
        assert_eq!(FunctionKey::new(0), None);
        assert_eq!(FunctionKey::new(25), None);
        let f24 = MainKey::Function(FunctionKey::new(24).unwrap());
        assert_eq!(
            label(&KeyStroke::new(ModifierSet::EMPTY, f24, None), None),
            "F24"
        );
    }
}

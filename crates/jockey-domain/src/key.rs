//! F1 キー入力の表示：押下の認識と表記（key-display.md）。

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::shared::{HoldSeconds, Millis, Modifier, ModifierSet, Span, combo_label};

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

/// 文字キーを押した瞬間の配列と Caps Lock で入力される文字。Shift なし・ありの両方を持ち、項目の
/// 修飾キーで選ぶ（KEY-R-2, KEY-R-4, KEY-INV-16。同時押しのまとめと残ったキーの項目で Shift が変わる：
/// KEY-R-21, KEY-R-22）。
#[derive(Clone, Copy, Debug)]
struct Typed {
    plain: Option<char>,
    shifted: Option<char>,
}

impl Typed {
    fn under(self, modifiers: ModifierSet) -> Option<char> {
        if modifiers.contains(Modifier::Shift) {
            self.shifted
        } else {
            self.plain
        }
    }
}

/// 1 回のキー入力。押下だけが入力される文字を持つ（Shell が求める）。
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    key: Key,
    edge: Edge,
}

#[derive(Clone, Copy, Debug)]
enum Edge {
    Down(Typed),
    Up,
}

impl KeyEvent {
    /// 押下。`plain`・`shifted` は Shift なし・ありで入力される文字（文字キー以外と、決まらないときは `None`）。
    pub fn down(key: Key, plain: Option<char>, shifted: Option<char>) -> Self {
        Self {
            key,
            edge: Edge::Down(Typed { plain, shifted }),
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

/// 表示の単位。`KeyState` でだけ作るので KEY-INV-3 を破る値はない。
#[derive(Debug)]
pub struct KeyStroke(Stroke);

#[derive(Debug)]
enum Stroke {
    /// キー名で表す（修飾キーなしの名前のキーもここ）。
    Combo(ModifierSet, MainKey),
    /// 空でない修飾キーの集合。
    ModifierOnly(ModifierSet),
    /// 入力される文字。修飾キー（空か Shift だけ）とキーは、押下中かを決めるために持つ（KEY-R-22）。
    Char(char, ModifierSet, MainKey),
    /// 同時押しでまとめた、通常キーが 2 つ以上の項目。通常キーは押した順で、キー名で表す（KEY-R-21、Q-KEY-15）。
    Chord(ModifierSet, Vec<MainKey>),
}

impl KeyStroke {
    /// 修飾キーと押した順の通常キーの項目（KEY-R-2, KEY-R-4, KEY-R-8, KEY-R-21, KEY-R-22, KEY-INV-3）。
    /// 通常キーがなければ修飾キー単独（呼ぶ側は修飾キーを空にしない）。
    fn of(modifiers: ModifierSet, mains: &[HeldMain]) -> Self {
        Self(match mains {
            [] => Stroke::ModifierOnly(modifiers),
            [main] => single(modifiers, main.key, main.typed.under(modifiers)),
            _ => Stroke::Chord(modifiers, mains.iter().map(|main| main.key).collect()),
        })
    }

    /// 項目のキー：修飾キーと、押した順の通常キー。
    fn keys(&self) -> (ModifierSet, &[MainKey]) {
        match &self.0 {
            Stroke::ModifierOnly(modifiers) => (*modifiers, &[]),
            Stroke::Combo(modifiers, key) | Stroke::Char(_, modifiers, key) => {
                (*modifiers, core::slice::from_ref(key))
            }
            Stroke::Chord(modifiers, keys) => (*modifiers, keys),
        }
    }

    pub fn is_modifier_only(&self) -> bool {
        matches!(self.0, Stroke::ModifierOnly(_))
    }

    /// `modifiers` か `mains` のどれかを項目のキーに含むか（KEY-R-22 の「他の押下中の項目に含まれる」）。
    fn shares(&self, modifiers: ModifierSet, mains: &[MainKey]) -> bool {
        let (own_modifiers, own_mains) = self.keys();
        own_modifiers.intersects(modifiers) || own_mains.iter().any(|key| mains.contains(key))
    }
}

/// 通常キーが 1 つの項目。修飾キーなし、または Shift だけを伴う文字キーは入力される文字、それ以外はキー名
/// （KEY-R-2, KEY-R-4, KEY-INV-3）。文字が決まらないキーはキー名（Q-KEY-11 の暫定）。
fn single(modifiers: ModifierSet, key: MainKey, ch: Option<char>) -> Stroke {
    let types_char = modifiers.is_empty() || modifiers == ModifierSet::EMPTY.with(Modifier::Shift);
    match (key, ch) {
        (MainKey::Character(_), Some(ch)) if types_char => Stroke::Char(ch, modifiers, key),
        _ => Stroke::Combo(modifiers, key),
    }
}

/// 項目の表記。長押しの秒数は項目の後ろに添える（「→ 1.2秒」。KEY-R-1, KEY-R-2, KEY-R-4, KEY-R-5,
/// KEY-R-11, KEY-R-14, KEY-R-19, KEY-R-21, KEY-INV-4）。
pub fn label(stroke: &KeyStroke, hold: Option<HoldSeconds>) -> String {
    let base = match &stroke.0 {
        Stroke::Char(ch, ..) => ch.to_string(),
        Stroke::ModifierOnly(modifiers) => combo_label(*modifiers, None),
        Stroke::Combo(modifiers, key) => combo_label(*modifiers, Some(&key.name())),
        Stroke::Chord(modifiers, keys) => {
            let names: Vec<String> = keys.iter().map(|key| key.name()).collect();
            combo_label(*modifiers, Some(&names.join(" + ")))
        }
    };
    match hold {
        Some(hold) => format!("{base} {}", hold.text()),
        None => base,
    }
}

/// 離したキー。修飾キーは左右とも離したときだけ（KEY-R-19）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Modifier(Modifier),
    Main(MainKey),
}

/// 離して押されていなくなったキー（`KeyAction::Release`）。
#[derive(Debug)]
pub struct Released(Part);

impl Released {
    /// このキーを含む、通常キーを含む項目か。その項目は押下中でなくなる（KEY-R-12, KEY-R-22, KEY-INV-19）。
    pub fn ends(&self, stroke: &KeyStroke) -> bool {
        let (modifiers, mains) = stroke.keys();
        !mains.is_empty()
            && match self.0 {
                Part::Modifier(modifier) => modifiers.contains(modifier),
                Part::Main(key) => mains.contains(&key),
            }
    }
}

/// `KeyState` が表示列に求める変化。
#[derive(Debug)]
pub enum KeyAction {
    /// 押下中の項目を足す。時刻は長押しの秒数の起点（KEY-R-1, KEY-R-4, KEY-R-8, KEY-R-11, KEY-R-22）。
    Add(KeyStroke, Millis),
    /// 押下中の修飾キー単独の項目を置き換える（KEY-R-8, KEY-R-9）。
    Replace(KeyStroke),
    /// まとめる先（`Shown` の `merge_target`）を消し、まとめた項目を最後に足す（KEY-R-21）。
    Merge(KeyStroke),
    /// `Released::ends` に当たる押下中の項目を離す（KEY-R-12, KEY-R-22）。
    Release(Released),
    /// 修飾キー単独の項目を離す（KEY-R-9, KEY-R-12）。
    ReleaseModifierOnly,
    /// 押下中の修飾キー単独の項目があれば消し、押して離した項目を足す（秒数なし。KEY-R-8, KEY-R-23）。
    Tap(KeyStroke),
}

/// 表示列から読んだ、F1 が判断に使う項目。`key_flow` が作る。
#[derive(Debug)]
pub struct Shown<'a> {
    held: Vec<&'a KeyStroke>,
    merge_target: Option<&'a KeyStroke>,
}

impl<'a> Shown<'a> {
    /// `held` は押下中の F1 の項目（古い順。KEY-R-22）、`merge_target` は通常キーを含む長押し中の項目のうち
    /// 最も新しいもの（KEY-R-21、Q-KEY-18 の暫定）。
    pub fn new(held: Vec<&'a KeyStroke>, merge_target: Option<&'a KeyStroke>) -> Self {
        Self { held, merge_target }
    }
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

/// 押下を受け取って、まだ離していない通常キー（`HeldKeys` の 1 つ）。
#[derive(Clone, Copy, Debug)]
struct HeldMain {
    key: MainKey,
    typed: Typed,
}

/// 残ったキーの待ち（KEY-R-22 の `LeftoverWait`）。残ったキーは、押されている修飾キーと `mains`（押した順）。
#[derive(Debug, Default)]
enum Leftover {
    #[default]
    NoWait,
    Waiting {
        mains: Vec<MainKey>,
        since: Millis,
    },
}

/// F1 の状態：修飾キーの追跡、押下中の通常キー（押した順）、押下を受け取っていないキー、残ったキーの待ち。
#[derive(Debug, Default)]
pub struct KeyState {
    tracker: Tracker,
    held_keys: Vec<HeldMain>,
    suppressed: BTreeSet<Key>,
    leftover: Leftover,
}

impl KeyState {
    /// キー入力を認識する（KEY-R-2, KEY-R-4〜KEY-R-9, KEY-R-12, KEY-R-18, KEY-R-19, KEY-R-21〜KEY-R-23）。
    pub fn recognize(
        &mut self,
        event: KeyEvent,
        now: Millis,
        shown: &Shown<'_>,
    ) -> Option<KeyAction> {
        match (event.edge, event.key) {
            (Edge::Down(typed), key) => self.press(key, typed, now, shown.merge_target),
            (Edge::Up, Key::Main(key)) if self.is_unpressed_release(key) => {
                Some(self.tap(key, now, shown))
            }
            (Edge::Up, _) => {
                let action = self.release(event.key);
                if let Some(KeyAction::Release(released)) = &action {
                    self.follow_release(released, now, shown);
                }
                action
            }
        }
    }

    /// 待ちの起点からしきい値が経っていれば、残ったキーの項目を起点つきで返して待ちを抜ける。
    /// 残ったキーが修飾キーだけなら修飾キーのみ押下中に移る（KEY-R-22, KEY-INV-20）。
    pub fn settle_leftover(&mut self, now: Millis, threshold: Span) -> Option<KeyAction> {
        if self
            .leftover_deadline(threshold)
            .is_none_or(|due| now < due)
        {
            return None;
        }
        let Leftover::Waiting { mains, since } = core::mem::take(&mut self.leftover) else {
            return None;
        };
        let mains: Vec<HeldMain> = mains.into_iter().filter_map(|key| self.held(key)).collect();
        let modifiers = self.held_modifiers();
        if mains.is_empty() {
            let Tracker::Combined { held } = core::mem::take(&mut self.tracker) else {
                return None; // 待ちの間は修飾キーが押されていれば組み合わせ済み
            };
            self.tracker = Tracker::ModOnly {
                held,
                pressed: modifiers,
            };
        }
        Some(KeyAction::Add(KeyStroke::of(modifiers, &mains), since))
    }

    /// 残ったキーの項目を足す時刻（KEY-R-22。`next_deadline` に入れる）。
    pub fn leftover_deadline(&self, threshold: Span) -> Option<Millis> {
        match self.leftover {
            Leftover::Waiting { since, .. } => Some(since + threshold),
            Leftover::NoWait => None,
        }
    }

    /// マウス操作がラベルを作る瞬間に呼ぶ。修飾キー単独の項目を消すべきなら `true`（KEY-R-10）。
    /// 修飾キーを伴うなら残ったキーの待ちをやめる（KEY-R-22、Q-KEY-17 の暫定）。
    pub fn on_mouse(&mut self) -> bool {
        if !self.held_modifiers().is_empty() {
            self.leftover = Leftover::NoWait;
        }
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

    /// 取りこぼした（ADR-0006 の 5）。一覧が届くまでの押し続けは分からないので、残ったキーの待ちをやめる（KEY-INV-20）。
    pub fn lose_input(&mut self) {
        self.leftover = Leftover::NoWait;
    }

    /// 追跡を OS 上の押下の一覧に合わせる（OV-R-7、ADR-0006 の 5）。追跡していて一覧にないキーは
    /// 離したとみなし、その離しの `KeyAction` を返す。一覧にあって追跡していないキーは、離すまで
    /// 使わないキーにする（KEY-R-18、KEY-INV-6、KEY-INV-11）。追跡していて一覧にあるキーはそのまま。
    /// 取りこぼしの間の押し続けは分からないので、残ったキーの待ちはやめる。
    pub fn resync(&mut self, pressed: &PressedKeys) -> Vec<KeyAction> {
        let tracked: BTreeSet<Key> = self.tracked().collect();
        self.suppressed = pressed.0.difference(&tracked).copied().collect();
        self.leftover = Leftover::NoWait;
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
            .chain(self.held_keys.iter().map(|held| Key::Main(held.key)))
    }

    /// 押すが届かずに離すだけ届いた通常キーで、修飾キーが押されているか（KEY-R-23）。
    fn is_unpressed_release(&self, key: MainKey) -> bool {
        self.held(key).is_none()
            && !self.suppressed.contains(&Key::Main(key))
            && !self.held_modifiers().is_empty()
    }

    /// いま押して離したものとして、押されている修飾キーとの組み合わせを返す。入力される文字は届いていない
    /// のでキー名で表す。離した後は、押して離したときと同じく残った修飾キーを待つ（KEY-R-22, KEY-R-23）。
    fn tap(&mut self, key: MainKey, now: Millis, shown: &Shown<'_>) -> KeyAction {
        let modifiers = self.held_modifiers();
        self.combine();
        // 置き換えで消える修飾キー単独の項目は、残った修飾キーを見せている項目に数えない
        let visible = shown
            .held
            .iter()
            .any(|stroke| !stroke.is_modifier_only() && stroke.shares(modifiers, &[]));
        self.leftover = if visible {
            Leftover::NoWait
        } else {
            Leftover::Waiting {
                mains: Vec::new(),
                since: now,
            }
        };
        KeyAction::Tap(KeyStroke(single(modifiers, key, None)))
    }

    fn held(&self, key: MainKey) -> Option<HeldMain> {
        self.held_keys.iter().find(|held| held.key == key).copied()
    }

    fn press(
        &mut self,
        key: Key,
        typed: Typed,
        now: Millis,
        target: Option<&KeyStroke>,
    ) -> Option<KeyAction> {
        if self.suppressed.contains(&key) {
            return None; // KEY-INV-6
        }
        match key {
            Key::Modifier(modifier, side) => self.press_modifier(modifier, side, now, target),
            Key::Main(key) => self.press_main(HeldMain { key, typed }, now, target),
        }
    }

    fn press_modifier(
        &mut self,
        modifier: Modifier,
        side: Side,
        now: Millis,
        target: Option<&KeyStroke>,
    ) -> Option<KeyAction> {
        let waiting = matches!(self.leftover, Leftover::Waiting { .. });
        match &mut self.tracker {
            Tracker::Idle => {
                let held = BTreeSet::from([(modifier, side)]);
                if target.is_none() && !waiting {
                    let pressed = ModifierSet::EMPTY.with(modifier);
                    self.tracker = Tracker::ModOnly { held, pressed };
                    return Some(KeyAction::Add(
                        KeyStroke(Stroke::ModifierOnly(pressed)),
                        now,
                    ));
                }
                // 長押し中の項目にまとめる（KEY-R-8, KEY-R-21）か、残ったキーに入れる（KEY-R-22）
                self.tracker = Tracker::Combined { held };
            }
            Tracker::ModOnly { held, pressed } => {
                // オートリピートと、すでに押している修飾キーの反対側は表記を変えない（KEY-INV-5, KEY-R-19）
                let grown = pressed.with(modifier);
                if !held.insert((modifier, side)) || grown == *pressed {
                    return None;
                }
                *pressed = grown;
                return Some(KeyAction::Replace(KeyStroke(Stroke::ModifierOnly(grown))));
            }
            Tracker::Combined { held } => {
                // オートリピートと反対側は何も変えない（KEY-INV-5, KEY-R-19）。足した修飾キーは次の組み合わせに入る（KEY-R-7）
                let newly = !held.iter().any(|&(held, _)| held == modifier);
                if !held.insert((modifier, side)) || !newly {
                    return None;
                }
            }
        }
        let Some(target) = target else {
            if let Leftover::Waiting { since, .. } = &mut self.leftover {
                *since = now; // 暫定、Q-KEY-6
            }
            return None;
        };
        // 足した修飾キーは残ったキーで、まとめた項目に含まれて見えるので、残ったキーの項目は出さない（KEY-R-22）
        self.leftover = Leftover::NoWait;
        Some(KeyAction::Merge(
            self.merged(target, Part::Modifier(modifier)),
        ))
    }

    fn press_main(
        &mut self,
        main: HeldMain,
        now: Millis,
        target: Option<&KeyStroke>,
    ) -> Option<KeyAction> {
        if self.held(main.key).is_some() {
            return None; // オートリピート（KEY-INV-5）
        }
        self.held_keys.push(main);
        self.leftover = Leftover::NoWait; // KEY-R-22
        // 修飾キー単独の項目が押下中なら、まとめずに置き換える（KEY-R-8, KEY-R-21）
        let modifier_only = matches!(self.tracker, Tracker::ModOnly { .. });
        if let Some(target) = target.filter(|_| !modifier_only) {
            return Some(KeyAction::Merge(self.merged(target, Part::Main(main.key))));
        }
        let stroke = KeyStroke::of(self.held_modifiers(), &[main]);
        Some(if self.combine() {
            KeyAction::Replace(stroke)
        } else {
            KeyAction::Add(stroke, now)
        })
    }

    /// まとめる先の項目のキーに `part` を足した項目。修飾キーの後に通常キーを押した順に並ぶ（KEY-R-21）。
    fn merged(&self, target: &KeyStroke, part: Part) -> KeyStroke {
        let (modifiers, mains) = target.keys();
        let (modifiers, added) = match part {
            Part::Modifier(modifier) => (modifiers.with(modifier), None),
            Part::Main(key) => (modifiers, Some(key)),
        };
        let mains: Vec<HeldMain> = mains
            .iter()
            .copied()
            .chain(added)
            .filter_map(|key| self.held(key))
            .collect();
        KeyStroke::of(modifiers, &mains)
    }

    fn release(&mut self, key: Key) -> Option<KeyAction> {
        if self.suppressed.remove(&key) {
            return None; // KEY-INV-6
        }
        match key {
            Key::Main(main) => {
                let at = self.held_keys.iter().position(|held| held.key == main)?;
                self.held_keys.remove(at);
                Some(KeyAction::Release(Released(Part::Main(main))))
            }
            Key::Modifier(modifier, side) => self.release_modifier(modifier, side),
        }
    }

    /// 修飾キーを左右とも離したら、それを含む項目を離す。修飾キーのみ押下中なら、すべて離したときだけ
    /// 単独の項目を離す。すべて離したら待機に戻る（KEY-R-7, KEY-R-9, KEY-R-19, KEY-R-22, KEY-INV-7）。
    fn release_modifier(&mut self, modifier: Modifier, side: Side) -> Option<KeyAction> {
        let (Tracker::ModOnly { held, .. } | Tracker::Combined { held }) = &mut self.tracker else {
            return None;
        };
        if !held.remove(&(modifier, side)) || held.iter().any(|&(held, _)| held == modifier) {
            return None;
        }
        let all_released = held.is_empty();
        let modifier_only = matches!(self.tracker, Tracker::ModOnly { .. });
        if all_released {
            self.tracker = Tracker::Idle;
        }
        match (modifier_only, all_released) {
            (false, _) => Some(KeyAction::Release(Released(Part::Modifier(modifier)))),
            (true, true) => Some(KeyAction::ReleaseModifierOnly),
            (true, false) => None,
        }
    }

    /// 離したキーで残ったキーの待ちを始める、または待ちの残ったキーを減らす（KEY-R-22, KEY-INV-20）。
    fn follow_release(&mut self, released: &Released, now: Millis, shown: &Shown<'_>) {
        if let Some(next) = self.leftover_after(released, now, shown) {
            self.leftover = next;
            return;
        }
        let none_left = self.held_modifiers().is_empty();
        let Leftover::Waiting { mains, since } = &mut self.leftover else {
            return;
        };
        if let Part::Main(key) = released.0 {
            if !mains.contains(&key) {
                return; // 残ったキーではない
            }
            mains.retain(|&main| main != key);
        }
        if mains.is_empty() && none_left {
            self.leftover = Leftover::NoWait;
        } else {
            *since = now; // 残ったキーの集まりが変わった（暫定、Q-KEY-6）
        }
    }

    /// 押下中の項目のキーの一部を離して始まる待ち。止まる項目がない・残るキーがないなら `None`。
    /// 残ったキーが他の押下中の項目に見えているなら待ちなし。修飾キーのみ押下中は当てはめない（Q-KEY-16）。
    fn leftover_after(
        &self,
        released: &Released,
        now: Millis,
        shown: &Shown<'_>,
    ) -> Option<Leftover> {
        if matches!(self.tracker, Tracker::ModOnly { .. }) {
            return None;
        }
        let ended = shown
            .held
            .iter()
            .rev()
            .find(|stroke| released.ends(stroke))?;
        let (item_modifiers, item_mains) = ended.keys();
        let mains: Vec<MainKey> = item_mains
            .iter()
            .copied()
            .filter(|&key| released.0 != Part::Main(key))
            .collect();
        let rest_modifiers = match released.0 {
            Part::Modifier(modifier) => item_modifiers.without(modifier),
            Part::Main(_) => item_modifiers,
        };
        if mains.is_empty() && rest_modifiers.is_empty() {
            return None;
        }
        let modifiers = self.held_modifiers();
        let visible = shown
            .held
            .iter()
            .filter(|stroke| !released.ends(stroke))
            .any(|stroke| stroke.shares(modifiers, &mains));
        Some(if visible {
            Leftover::NoWait
        } else {
            Leftover::Waiting { mains, since: now }
        })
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

    // KEY-R-2（暫定、Q-KEY-11）：文字が決まらない文字キーはキー名で表す
    #[test]
    fn key_r_2_q_key_11_character_key_without_char_uses_key_name() {
        let key = MainKey::character('^');
        let shift = ModifierSet::EMPTY.with(Modifier::Shift);
        assert_eq!(
            label(&KeyStroke(single(ModifierSet::EMPTY, key, None)), None),
            "^"
        );
        assert_eq!(
            label(&KeyStroke(single(shift, key, None)), None),
            "Shift + ^"
        );
    }

    #[test]
    fn key_r_2_letter_key_name_is_uppercase() {
        let ctrl = ModifierSet::EMPTY.with(Modifier::Ctrl);
        assert_eq!(
            label(
                &KeyStroke(single(ctrl, MainKey::character('c'), Some('c'))),
                None
            ),
            "Ctrl + C"
        );
    }

    // KEY-R-1：ファンクションキーは F1〜F24 のキー名で表す
    #[test]
    fn key_r_1_function_keys_are_f1_to_f24() {
        assert_eq!(FunctionKey::new(0), None);
        assert_eq!(FunctionKey::new(25), None);
        let f24 = MainKey::Function(FunctionKey::new(24).unwrap());
        assert_eq!(
            label(&KeyStroke(single(ModifierSet::EMPTY, f24, None)), None),
            "F24"
        );
    }
}

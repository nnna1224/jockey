//! 仮想キーを `Key` に直す純粋な変換（ADR-0004 の 2）。OS は呼ばず、配列が要る名前は `cap_of` で受け取る。

use jockey_app::{FunctionKey, Key, MainKey, Modifier, NamedKey, Side};

/// `RAWKEYBOARD.Flags` の E0（拡張キー）と E1。
const E0: u16 = 0x2;
const E1: u16 = 0x4;
/// 右 Shift の MakeCode。
const RIGHT_SHIFT_MAKE: u16 = 0x36;

/// 仮想キー・MakeCode・Flags をキーに直す。表示の対象でないキーは `None`。
/// `cap_of` は記号・テンキーのキー名に使う文字を配列から求める（英字・数字は仮想キーそのまま）。
pub(super) fn classify(
    vk: u16,
    make: u16,
    flags: u16,
    cap_of: impl FnOnce(u16) -> Option<char>,
) -> Option<Key> {
    let side = |right: bool| if right { Side::Right } else { Side::Left };
    let modifier = |modifier, right| Some(Key::Modifier(modifier, side(right)));
    let main = |key| Some(Key::Main(key));
    match vk {
        // E0 付きの Shift はテンキー・矢印キーに伴う偽の Shift なので捨てる
        0x10 if flags & E0 != 0 => None,
        0x10 => modifier(Modifier::Shift, make == RIGHT_SHIFT_MAKE),
        // E1 付きの Ctrl は Pause キーの前置きなので捨てる
        0x11 if flags & E1 != 0 => None,
        0x11 => modifier(Modifier::Ctrl, flags & E0 != 0),
        0x12 => modifier(Modifier::Alt, flags & E0 != 0),
        0xA0 | 0xA1 => modifier(Modifier::Shift, vk == 0xA1),
        0xA2 | 0xA3 => modifier(Modifier::Ctrl, vk == 0xA3),
        0xA4 | 0xA5 => modifier(Modifier::Alt, vk == 0xA5),
        0x5B | 0x5C => modifier(Modifier::Win, vk == 0x5C),
        0x70..=0x87 => main(MainKey::Function(FunctionKey::new((vk - 0x6F) as u8)?)),
        0x30..=0x39 | 0x41..=0x5A => main(MainKey::character(char::from(vk as u8))),
        0x60..=0x6B | 0x6D..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2 => {
            main(MainKey::character(cap_of(vk)?))
        }
        _ => main(MainKey::Named(named(vk)?)),
    }
}

fn named(vk: u16) -> Option<NamedKey> {
    Some(match vk {
        0x0D => NamedKey::Enter,
        0x20 => NamedKey::Space,
        0x09 => NamedKey::Tab,
        0x1B => NamedKey::Escape,
        0x08 => NamedKey::Backspace,
        0x2E => NamedKey::Delete,
        0x2D => NamedKey::Insert,
        0x24 => NamedKey::Home,
        0x23 => NamedKey::End,
        0x21 => NamedKey::PageUp,
        0x22 => NamedKey::PageDown,
        0x25 => NamedKey::ArrowLeft,
        0x26 => NamedKey::ArrowUp,
        0x27 => NamedKey::ArrowRight,
        0x28 => NamedKey::ArrowDown,
        0x14 => NamedKey::CapsLock,
        0x90 => NamedKey::NumLock,
        0x91 => NamedKey::ScrollLock,
        0x2C => NamedKey::PrintScreen,
        0x13 => NamedKey::Pause,
        0x5D => NamedKey::ContextMenu,
        // 半角/全角は押すたびに VK_OEM_AUTO と VK_OEM_ENLW が入れ替わる。Alt を伴うと VK_KANJI
        0xF3 | 0xF4 | 0x19 => NamedKey::HankakuZenkaku,
        0x1C => NamedKey::Henkan,
        0x1D => NamedKey::Muhenkan,
        0xF2 | 0x15 => NamedKey::KatakanaHiragana,
        _ => return None,
    })
}

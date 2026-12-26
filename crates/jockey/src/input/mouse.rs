//! `RAWMOUSE` のボタンの通知とホイールの量を `MouseInput` に直す純粋な変換（ADR-0004 の 2・3・10）。

use jockey_app::{MouseButton, MouseInput, Point, WheelDirection};

/// ホイールの 1 目盛り（WHEEL_DELTA）。
const NOTCH: i32 = 120;
const WHEEL: u16 = 0x400;
const HWHEEL: u16 = 0x800;

/// 通知のビット（押下・離し）と、物理ボタンの順のボタン。左右は入れ替え前。
const BUTTONS: [(u16, u16, MouseButton); 5] = [
    (0x001, 0x002, MouseButton::Left),
    (0x004, 0x008, MouseButton::Right),
    (0x010, 0x020, MouseButton::Middle),
    (0x040, 0x080, MouseButton::X1),
    (0x100, 0x200, MouseButton::X2),
];

/// 方向ごとに積算したホイールの量。方向が変わったら積算を捨てる（ADR-0004 の 10）。
#[derive(Default)]
pub(super) struct Wheel {
    vertical: i32,
    horizontal: i32,
}

/// `GetAsyncKeyState` で読むボタンの仮想キーと、物理ボタンの順のボタン。左右は入れ替え前。
pub(super) const BUTTON_KEYS: [(u16, MouseButton); 5] = [
    (0x01, MouseButton::Left),
    (0x02, MouseButton::Right),
    (0x04, MouseButton::Middle),
    (0x05, MouseButton::X1),
    (0x06, MouseButton::X2),
];

/// 物理ボタンを操作の意味のボタンに直す。`swapped` は主・副ボタンの入れ替え（OV-R-12）。
pub(super) fn primary(button: MouseButton, swapped: bool) -> MouseButton {
    match (swapped, button) {
        (true, MouseButton::Left) => MouseButton::Right,
        (true, MouseButton::Right) => MouseButton::Left,
        _ => button,
    }
}

impl Wheel {
    /// 1 回の通知を入力の列にする。`position` は押した位置（MOU-R-16）。移動だけなら空。
    pub(super) fn inputs(
        &mut self,
        flags: u16,
        data: u16,
        swapped: bool,
        position: Point,
    ) -> Vec<MouseInput> {
        let buttons = BUTTONS.iter().flat_map(|&(down, up, button)| {
            let button = primary(button, swapped);
            [
                (flags & down != 0).then_some(MouseInput::ButtonDown(button, position)),
                (flags & up != 0).then_some(MouseInput::ButtonUp(button)),
            ]
            .into_iter()
            .flatten()
        });
        let delta = i32::from(data as i16);
        let vertical = (flags & WHEEL != 0).then(|| {
            notches(
                &mut self.vertical,
                delta,
                WheelDirection::Up,
                WheelDirection::Down,
            )
        });
        let horizontal = (flags & HWHEEL != 0).then(|| {
            notches(
                &mut self.horizontal,
                delta,
                WheelDirection::Right,
                WheelDirection::Left,
            )
        });
        buttons
            .chain(vertical.into_iter().chain(horizontal).flatten())
            .collect()
    }
}

/// 積算に足し、達した目盛りの数だけ入力を返す。正の量が `positive` の向き。
fn notches(
    total: &mut i32,
    delta: i32,
    positive: WheelDirection,
    negative: WheelDirection,
) -> impl Iterator<Item = MouseInput> {
    *total = if total.signum() * delta.signum() < 0 {
        delta
    } else {
        *total + delta
    };
    let count = (*total / NOTCH).unsigned_abs() as usize;
    let direction = if *total > 0 { positive } else { negative };
    *total %= NOTCH;
    core::iter::repeat_n(MouseInput::Wheel(direction), count)
}

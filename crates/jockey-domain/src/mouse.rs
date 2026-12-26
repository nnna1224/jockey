//! F2 マウス操作の表示：ボタンの押下状態、ダブルクリックの判定、ラベル（mouse-display.md）。

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::shared::{Millis, ModifierSet, Span, combo_label};

/// 表示の対象にするボタン（MOU-R-1, MOU-R-3）。左右は操作の意味で表す（OV-R-12）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// ダブルクリックにまとめるボタン。X1・X2 は表記が決まらないのでまとめない（Q-MOU-13 の暫定）。
#[derive(Clone, Copy, Debug)]
enum DoubleButton {
    Left,
    Right,
    Middle,
}

impl DoubleButton {
    fn of(button: MouseButton) -> Option<Self> {
        match button {
            MouseButton::Left => Some(Self::Left),
            MouseButton::Right => Some(Self::Right),
            MouseButton::Middle => Some(Self::Middle),
            MouseButton::X1 | MouseButton::X2 => None,
        }
    }

    fn button(self) -> MouseButton {
        match self {
            Self::Left => MouseButton::Left,
            Self::Right => MouseButton::Right,
            Self::Middle => MouseButton::Middle,
        }
    }
}

/// ホイールの回転方向（左右はチルト・横ホイール。MOU-R-11）。
#[derive(Clone, Copy, Debug)]
pub enum WheelDirection {
    Up,
    Down,
    Left,
    Right,
}

/// 画面上の位置（物理ピクセル）。ダブルクリックの判定にだけ使う（MOU-R-16）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// 表示に使うマウス入力。押下は押した位置を持つ（MOU-R-16）。カーソル移動は含めない（MOU-INV-7）。
#[derive(Clone, Copy, Debug)]
pub enum MouseInput {
    ButtonDown(MouseButton, Point),
    ButtonUp(MouseButton),
    Wheel(WheelDirection),
}

/// Windows のダブルクリックの判定の値（MOU-R-16）。Shell が `GetDoubleClickTime`・
/// `SM_CXDOUBLECLK`・`SM_CYDOUBLECLK` から作る。
#[derive(Clone, Copy, Debug)]
pub struct DoubleClickSpec {
    interval: Span,
    width: u32,
    height: u32,
}

impl DoubleClickSpec {
    pub const fn new(interval: Span, width: u32, height: u32) -> Self {
        Self {
            interval,
            width,
            height,
        }
    }
}

impl Default for DoubleClickSpec {
    /// Windows の既定値（500 ms、4×4 ピクセル）。Shell が実際の値を渡すまでの間だけ使う。
    fn default() -> Self {
        Self::new(Span::from_ms(500), 4, 4)
    }
}

/// 画面に出す 1 つのラベル。修飾キーは押した瞬間のもので、後から変わらない（MOU-INV-3）。
#[derive(Clone, Copy, Debug)]
pub struct MouseLabel {
    kind: LabelKind,
    modifiers: ModifierSet,
}

#[derive(Clone, Copy, Debug)]
enum LabelKind {
    Click(MouseButton),
    DoubleClick(DoubleButton),
    Wheel(WheelDirection),
}

impl MouseLabel {
    pub fn button(&self) -> Option<MouseButton> {
        match self.kind {
            LabelKind::Click(button) => Some(button),
            LabelKind::DoubleClick(button) => Some(button.button()),
            LabelKind::Wheel(_) => None,
        }
    }
}

/// `apply` が表示列に求める変化。
#[derive(Clone, Copy, Debug)]
pub enum MouseAction {
    /// 押下中のラベルを足す（MOU-R-1, MOU-R-2, MOU-R-4, MOU-R-10）。
    Press(MouseLabel),
    /// そのボタンの最も新しいラベル（1 回目）をダブルクリックのラベルに置き換えて押下中に戻す。
    /// 押し出されてもうなければ足す（MOU-R-16、MOU-INV-11）。
    Double(MouseButton, MouseLabel),
    /// 押下状態を持たないラベルを足す（MOU-R-11）。
    Turn(MouseLabel),
    /// そのボタンのラベルを離す（MOU-R-4）。
    Release(MouseButton),
}

/// OS 上でいま押されているボタンの一覧（OV-R-7。Shell の入力スレッドが作る）。
#[derive(Debug, Default)]
pub struct PressedButtons(BTreeSet<MouseButton>);

impl FromIterator<MouseButton> for PressedButtons {
    fn from_iter<I: IntoIterator<Item = MouseButton>>(buttons: I) -> Self {
        Self(buttons.into_iter().collect())
    }
}

/// ダブルクリックの 1 回目になりうる直前の押下（`PendingClick`）。メモリにだけ持つ（MOU-INV-5）。
#[derive(Clone, Copy, Debug)]
struct Click {
    button: MouseButton,
    at: Millis,
    position: Point,
    modifiers: ModifierSet,
}

impl Click {
    /// `self` を 1 回目として `second` がダブルクリックになるか。Windows と同じく、同じボタンで、
    /// 間隔以内、1 回目の位置を中心とする矩形の中（MOU-R-16）。修飾キーが違えばならない（MOU-INV-12）。
    fn pairs_with(&self, second: &Click, spec: DoubleClickSpec) -> bool {
        let within = |delta: i32, size: u32| delta.unsigned_abs() <= size / 2;
        self.button == second.button
            && self.modifiers == second.modifiers
            && second.at.since(self.at) <= spec.interval
            && within(second.position.x - self.position.x, spec.width)
            && within(second.position.y - self.position.y, spec.height)
    }
}

/// F2 の状態：押下を受け取ったボタンと、ダブルクリックの 1 回目の記録（`MouseDisplayState`）。
#[derive(Debug, Default)]
pub struct MouseState {
    pressed: BTreeSet<MouseButton>,
    pending: Option<Click>,
}

impl MouseState {
    /// マウス入力と、その瞬間に押されている修飾キー、押した時刻からラベルを決める
    /// （MOU-R-2, MOU-R-5, MOU-R-10, MOU-R-13, MOU-R-16、OV-R-6）。
    pub fn apply(
        &mut self,
        input: MouseInput,
        modifiers: ModifierSet,
        spec: DoubleClickSpec,
        at: Millis,
    ) -> Option<MouseAction> {
        match input {
            MouseInput::ButtonDown(button, position) => {
                self.pressed.insert(button);
                let click = Click {
                    button,
                    at,
                    position,
                    modifiers,
                };
                // 判定を満たせば 1 回目の記録を捨てるので、3 回目は新しい 1 回目になる（MOU-R-16）
                let double = self
                    .pending
                    .take()
                    .filter(|first| first.pairs_with(&click, spec))
                    .and_then(|_| DoubleButton::of(button));
                Some(match double {
                    Some(double) => MouseAction::Double(
                        button,
                        MouseLabel {
                            kind: LabelKind::DoubleClick(double),
                            modifiers,
                        },
                    ),
                    None => {
                        self.pending = Some(click);
                        MouseAction::Press(MouseLabel {
                            kind: LabelKind::Click(button),
                            modifiers,
                        })
                    }
                })
            }
            MouseInput::Wheel(direction) => Some(MouseAction::Turn(MouseLabel {
                kind: LabelKind::Wheel(direction),
                modifiers,
            })),
            // 押下を受け取っていないボタンの離しは何もしない（MOU-R-13、MOU-INV-9）
            MouseInput::ButtonUp(button) => self
                .pressed
                .remove(&button)
                .then_some(MouseAction::Release(button)),
        }
    }

    /// 押下状態を OS 上の一覧に合わせる。押下を受け取っていて一覧にないボタンは離したとみなして返す。
    /// 一覧にあって押下を受け取っていないボタンは `Released` のまま（MOU-R-13、ADR-0006 の 5）。
    pub fn resync(&mut self, pressed: &PressedButtons) -> Vec<MouseButton> {
        let gone = self.pressed.difference(&pressed.0).copied().collect();
        self.pressed.retain(|button| pressed.0.contains(button));
        gone
    }

    /// 入力を取りこぼしたとき、ダブルクリックの 1 回目の記録を捨てる（取りこぼしをまたいでまとめない。ADR-0006 の 5）。
    pub fn forget_click(&mut self) {
        self.pending = None;
    }

    /// 表示停止に入ったとき、押下状態とダブルクリックの 1 回目の記録を捨てる（MOU-R-6、MOU-INV-6）。
    pub fn stop(&mut self) {
        *self = Self::default();
    }
}

/// ラベルの表記（MOU-R-1, MOU-R-5, MOU-R-11, MOU-R-16）。
pub fn label_text(label: &MouseLabel) -> String {
    let name = match label.kind {
        LabelKind::Click(MouseButton::Left) => "左クリック",
        LabelKind::Click(MouseButton::Right) => "右クリック",
        LabelKind::Click(MouseButton::Middle) => "中クリック",
        LabelKind::Click(MouseButton::X1) => "戻る",
        LabelKind::Click(MouseButton::X2) => "進む",
        LabelKind::DoubleClick(DoubleButton::Left) => "左ダブルクリック",
        LabelKind::DoubleClick(DoubleButton::Right) => "右ダブルクリック",
        LabelKind::DoubleClick(DoubleButton::Middle) => "中ダブルクリック",
        LabelKind::Wheel(WheelDirection::Up) => "ホイール↑",
        LabelKind::Wheel(WheelDirection::Down) => "ホイール↓",
        LabelKind::Wheel(WheelDirection::Left) => "ホイール←",
        LabelKind::Wheel(WheelDirection::Right) => "ホイール→",
    };
    combo_label(label.modifiers, Some(name))
}

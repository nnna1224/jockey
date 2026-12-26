//! F2 マウス操作の表示：クリック・ホイールのラベル（mouse-display.md）。

use alloc::string::String;

use crate::shared::{ModifierSet, combo_label};

/// 表示の対象にするボタン（MOU-R-1, MOU-R-3）。左右は操作の意味で表す（OV-R-12）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// ホイールの回転方向（左右はチルト・横ホイール。MOU-R-11）。
#[derive(Clone, Copy, Debug)]
pub enum WheelDirection {
    Up,
    Down,
    Left,
    Right,
}

/// 表示に使うマウス入力。カーソル移動は含めない（MOU-INV-7）。
#[derive(Clone, Copy, Debug)]
pub enum MouseInput {
    ButtonDown(MouseButton),
    ButtonUp(MouseButton),
    Wheel(WheelDirection),
}

/// 画面に出す 1 つのラベル。修飾キーは押した瞬間のもので、後から変わらない（MOU-INV-3）。
#[derive(Clone, Copy, Debug)]
pub struct MouseLabel {
    kind: LabelKind,
    modifiers: ModifierSet,
}

#[derive(Clone, Copy, Debug)]
enum LabelKind {
    Button(MouseButton),
    Wheel(WheelDirection),
}

impl MouseLabel {
    pub fn button(&self) -> Option<MouseButton> {
        match self.kind {
            LabelKind::Button(button) => Some(button),
            LabelKind::Wheel(_) => None,
        }
    }
}

/// `recognize` が表示列に求める変化。
#[derive(Clone, Copy, Debug)]
pub enum MouseAction {
    /// 押下中のラベルを足す（MOU-R-1, MOU-R-2, MOU-R-4）。
    Press(MouseLabel),
    /// 押下状態を持たないラベルを足す（MOU-R-11）。
    Turn(MouseLabel),
    /// そのボタンのラベルを離す（MOU-R-4）。押下を受け取っていなければ何も起きない（MOU-R-13）。
    Release(MouseButton),
}

/// マウス入力と、その瞬間に押されている修飾キーからラベルを決める（MOU-R-5, OV-R-6）。
pub fn recognize(input: MouseInput, modifiers: ModifierSet) -> MouseAction {
    match input {
        MouseInput::ButtonDown(button) => MouseAction::Press(MouseLabel {
            kind: LabelKind::Button(button),
            modifiers,
        }),
        MouseInput::Wheel(direction) => MouseAction::Turn(MouseLabel {
            kind: LabelKind::Wheel(direction),
            modifiers,
        }),
        MouseInput::ButtonUp(button) => MouseAction::Release(button),
    }
}

/// ラベルの表記（MOU-R-1, MOU-R-5, MOU-R-11）。
pub fn label_text(label: &MouseLabel) -> String {
    let name = match label.kind {
        LabelKind::Button(MouseButton::Left) => "左クリック",
        LabelKind::Button(MouseButton::Right) => "右クリック",
        LabelKind::Button(MouseButton::Middle) => "中クリック",
        LabelKind::Button(MouseButton::X1) => "戻る",
        LabelKind::Button(MouseButton::X2) => "進む",
        LabelKind::Wheel(WheelDirection::Up) => "ホイール↑",
        LabelKind::Wheel(WheelDirection::Down) => "ホイール↓",
        LabelKind::Wheel(WheelDirection::Left) => "ホイール←",
        LabelKind::Wheel(WheelDirection::Right) => "ホイール→",
    };
    combo_label(label.modifiers, Some(name))
}

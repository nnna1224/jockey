//! F2 マウス操作の表示のシナリオ（mouse-display.md。反復 1 の範囲。ダブルクリックは含まない）。
//! MOU-R-3（5 つ以外のボタン）は `MouseButton` が 5 つしか持たないので型で除かれる（Shell の classify が捨てる）。

mod common;

use common::*;
use jockey_app::MouseButton::{self, Left, Middle, Right, X1, X2};
use jockey_app::WheelDirection;

// MOU-R-1：左ボタンを押すとラベルが出る／5 つのボタンそれぞれが表示される
#[test]
fn mou_r_1_each_button_shows_label() {
    let cases: [(MouseButton, &str); 5] = [
        (Left, "左クリック"),
        (Right, "右クリック"),
        (Middle, "中クリック"),
        (X1, "戻る"),
        (X2, "進む"),
    ];
    for (button, shown) in cases {
        assert_eq!(Run::started().mouse_down(button).texts(), strs(&[shown]));
    }
}

// MOU-R-2：2 つのボタンを同時に押すとラベルは 2 つ
#[test]
fn mou_r_2_two_buttons_make_two_labels() {
    let run = Run::started().mouse_down(Left).mouse_down(Right);
    assert_eq!(run.texts(), strs(&["左クリック", "右クリック"]));
}

// MOU-R-13：押下を受け取っていないボタンの「離した」通知は無視する
#[test]
fn mou_r_13_release_of_button_pressed_before_launch_is_ignored() {
    let run = Run::started().mouse_up(Left);
    assert!(run.texts().is_empty());
}

// MOU-R-14：マウスのラベルはキーの項目と同じ表示列に時系列で並ぶ
#[test]
fn mou_r_14_labels_share_display_list_in_order() {
    let run = Run::started().tap_char(ch('A'), 'a').mouse_down(Left);
    assert_eq!(run.texts(), strs(&["a", "左クリック"]));
}

// MOU-R-4, MOU-INV-2：押している間は消えない
#[test]
fn mou_r_4_held_label_stays() {
    let run = Run::started().mouse_down(Left).wait(10_000);
    assert_eq!(run.texts(), strs(&["左クリック"]));
    assert_eq!(run.opacities(), [1.0]);
}

// MOU-R-4, MOU-INV-8：離すと表示時間のあと消える／表示時間ちょうどまでは消え始めない
#[test]
fn mou_r_4_released_label_disappears_after_display_and_fade() {
    let run = Run::started().mouse_down(Left).mouse_up(Left).wait(1999);
    assert_eq!(run.opacities(), [1.0]);
    let run = run.wait(301);
    assert!(run.texts().is_empty());
}

// MOU-R-10：消えていく途中（Shown・Fading）に押し直すと新しいラベルになり、元は時間で消える
#[test]
fn mou_r_10_repress_while_fading_adds_new_label() {
    for wait in [100, 2100] {
        let run = Run::started().click(Left).wait(wait);
        let before = run.opacities()[0];
        let run = run.mouse_down(Left);
        assert_eq!(run.texts(), strs(&["左クリック", "左クリック"]));
        assert!(run.opacities()[0] <= before && run.opacities()[1] == 1.0);
        let run = run.wait(2400);
        assert_eq!(
            run.texts(),
            strs(&["左クリック"]),
            "押下中の新しいラベルだけが残る"
        );
    }
}

// MOU-R-15, MOU-INV-10：上限ちょうどまでは何も消えない
#[test]
fn mou_r_15_up_to_capacity_nothing_is_removed() {
    let run = Run::started().fill(4).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "左クリック"]));
}

// MOU-R-15, MOU-INV-10：上限を超えると最も古い項目（F1 の項目・Fading のホイール↓）がすぐ消える
#[test]
fn mou_r_15_over_capacity_removes_oldest() {
    let key_oldest = Run::started().fill(5).mouse_down(Right);
    assert_eq!(
        key_oldest.texts(),
        strs(&["2", "3", "4", "5", "右クリック"])
    );
    let wheel_oldest = Run::started()
        .wheel(WheelDirection::Down)
        .wait(2100)
        .fill(4);
    assert!(
        wheel_oldest.opacities()[0] < 1.0,
        "最も古いホイール↓が Fading"
    );
    let wheel_oldest = wheel_oldest.mouse_down(Right);
    assert_eq!(
        wheel_oldest.texts(),
        strs(&["1", "2", "3", "4", "右クリック"])
    );
}

// MOU-R-15：F1 の項目で F2 のラベルが押し出される
#[test]
fn mou_r_15_key_item_pushes_out_label() {
    let run = Run::started().click(Left).fill(4).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// MOU-R-15, MOU-INV-2：押下中のラベルが押し出されると、離しても戻らない
#[test]
fn mou_r_15_pushed_out_held_label_never_returns() {
    let run = Run::started()
        .mouse_down(Left)
        .fill(4)
        .tap_char(ch('B'), 'b')
        .mouse_up(Left);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// MOU-R-11：4 方向のホイールが表示される（Shown で始まる）
#[test]
fn mou_r_11_wheel_directions() {
    let cases = [
        (WheelDirection::Up, "ホイール↑"),
        (WheelDirection::Down, "ホイール↓"),
        (WheelDirection::Left, "ホイール←"),
        (WheelDirection::Right, "ホイール→"),
    ];
    for (direction, shown) in cases {
        let run = Run::started().wheel(direction);
        assert_eq!(run.texts(), strs(&[shown]));
        assert_eq!(run.deadline(), Some(run.now + 2000), "Shown で始まる");
    }
}

// MOU-R-11, MOU-R-4, MOU-INV-8：ホイールのラベルは押し続けなくても消える
#[test]
fn mou_r_11_wheel_label_disappears() {
    let run = Run::started().wheel(WheelDirection::Down).wait(2300);
    assert!(run.texts().is_empty());
}

// MOU-R-11, MOU-R-15：連続回転で上限を超えると古いものから押し出される
#[test]
fn mou_r_11_continuous_wheel_keeps_last_five() {
    let run = (0..7).fold(Run::started(), |run, _| run.wheel(WheelDirection::Down));
    assert_eq!(run.texts(), strs(&["ホイール↓"; 5]));
}

// MOU-R-5：修飾キー＋クリック／修飾キー＋ホイール
#[test]
fn mou_r_5_modifier_with_click_and_wheel() {
    let click = Run::started().press(CTRL).mouse_down(Left);
    assert_eq!(click.texts(), strs(&["Ctrl + 左クリック"]));
    let wheel = Run::started().press(CTRL).wheel(WheelDirection::Up);
    assert_eq!(wheel.texts(), strs(&["Ctrl + ホイール↑"]));
    let two = Run::started().press(CTRL).press(SHIFT).mouse_down(Right);
    assert_eq!(two.texts(), strs(&["Ctrl + Shift + 右クリック"]));
}

// MOU-R-5, MOU-INV-3：押した後に修飾キーを押しても離してもラベルは変わらない
#[test]
fn mou_inv_3_label_keeps_modifiers_at_press() {
    let pressed_after = Run::started().mouse_down(Left).press(CTRL);
    assert_eq!(pressed_after.texts(), strs(&["左クリック", "Ctrl"]));
    let released_after = Run::started().press(CTRL).mouse_down(Left).up(CTRL);
    assert_eq!(released_after.texts(), strs(&["Ctrl + 左クリック"]));
}

// MOU-R-12, OV-R-6：修飾キーを押したままのクリックは組み合わせだけが残る
#[test]
fn mou_r_12_only_combo_remains() {
    let run = Run::started().press(CTRL).click(Left).up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + 左クリック"]));
}

// MOU-R-12, OV-R-6：修飾キーを押したまま 2 回操作しても修飾キー単独は残らない
#[test]
fn mou_r_12_two_operations_leave_no_modifier_item() {
    let run = Run::started()
        .press(CTRL)
        .click(Left)
        .wheel(WheelDirection::Up)
        .up(CTRL);
    assert_eq!(
        run.texts(),
        strs(&["Ctrl + 左クリック", "Ctrl + ホイール↑"])
    );
}

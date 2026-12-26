//! F2 マウス操作の表示のシナリオ（mouse-display.md）。
//! ダブルクリックの判定の値は、指定しなければ Windows の既定値（500 ms、4×4 ピクセル）。
//! MOU-R-3（5 つ以外のボタン）は `MouseButton` が 5 つしか持たないので型で除かれる（Shell の classify が捨てる）。

mod common;

use common::*;
use jockey_app::MouseButton::{self, Left, Middle, Right, X1, X2};
use jockey_app::{MouseInput, Point, WheelDirection};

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

// MOU-R-2, MOU-INV-1：2 つのボタンを同時に押すとラベルは 2 つ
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

// MOU-R-3：表示するボタンは 5 つだけ。`MouseButton` にボタンを足すとこの match が網羅でなくなり、コンパイルが通らない
// （5 つ以外のボタンの通知を捨てるのは Shell で、実機で確かめる）
#[test]
fn mou_r_3_only_five_buttons_are_shown() {
    for button in [Left, Right, Middle, X1, X2] {
        match button {
            Left | Right | Middle | X1 | X2 => {}
        }
        assert_eq!(Run::started().mouse_down(button).texts().len(), 1);
    }
}

// MOU-R-9, MOU-INV-7：カーソル移動だけではラベルを作らない。`MouseInput` は押す・離す・ホイールだけで、カーソル移動を
// 足すとこの match が網羅でなくなり、コンパイルが通らない（移動を捨てるのは Shell で、実機で確かめる）
#[test]
fn mou_r_9_cursor_move_is_not_an_input() {
    let inputs = [
        MouseInput::ButtonDown(Left, Point::new(0, 0)),
        MouseInput::ButtonUp(Left),
        MouseInput::Wheel(WheelDirection::Up),
    ];
    for input in inputs {
        let labels = match input {
            MouseInput::ButtonDown(..) | MouseInput::Wheel(_) => 1,
            MouseInput::ButtonUp(_) => 0,
        };
        let run = Run::started().send(jockey_app::Event::Mouse(input));
        assert_eq!(run.texts().len(), labels, "{input:?}");
    }
}

// MOU-R-4, MOU-INV-2：押している間は消えない
#[test]
fn mou_r_4_held_label_stays() {
    let run = Run::started().mouse_down(Left).wait(10_000);
    assert_eq!(run.texts(), strs(&["左クリック"]));
    assert_eq!(run.opacities(), [1.0]);
}

// MOU-R-4, MOU-INV-8, APR-R-15：離すと表示時間のあと消える／表示時間ちょうどまでは消え始めない
#[test]
fn mou_r_4_released_label_disappears_after_display_and_fade() {
    let run = Run::started().mouse_down(Left).mouse_up(Left).wait(1999);
    assert_eq!(run.opacities(), [1.0]);
    let run = run.wait(301);
    assert!(run.texts().is_empty());
}

// MOU-R-10, APR-R-16：消えていく途中（Shown・Fading）に押し直すと新しいラベルになり、元は時間で消える
#[test]
fn mou_r_10_repress_while_fading_adds_new_label() {
    // 間隔内（Shown）は位置を外して、間隔外（Fading）は同じ位置で押し直し、ダブルクリックの判定を満たさない
    for (wait, x) in [(100, 100), (2100, 0)] {
        let run = Run::started().click(Left).wait(wait);
        let before = run.opacities()[0];
        let run = run.mouse_down_at(Left, x, 0);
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

// MOU-R-16, MOU-INV-11：判定内の 2 回目の押下でダブルクリックにまとめ、Held になる
#[test]
fn mou_r_16_second_press_within_spec_merges_into_double() {
    let cases = [
        (Left, "左クリック", "左ダブルクリック"),
        (Right, "右クリック", "右ダブルクリック"),
        (Middle, "中クリック", "中ダブルクリック"),
    ];
    for (button, first, double) in cases {
        let run = Run::started().tap_char(ch('A'), 'a').click(button);
        assert_eq!(run.texts(), strs(&["a", first]));
        let run = run.mouse_down(button);
        assert_eq!(run.texts(), strs(&["a", double]), "同じ位置で置き換わる");
        assert_eq!(
            run.deadline(),
            Some(run.now + 2000 - 3),
            "a だけが数えている（Held）"
        );
    }
}

// MOU-R-16, MOU-R-4：ダブルクリックの表示時間は 2 回目を離してから数える
#[test]
fn mou_r_16_double_counts_display_time_from_second_release() {
    let run = Run::started().click(Left).mouse_down(Left).wait(1000);
    assert_eq!(run.opacities(), [1.0]);
    let run = run.mouse_up(Left);
    assert_eq!(run.deadline(), Some(run.now + 2000));
}

// MOU-R-16, MOU-R-10（境界）：間隔を過ぎた 2 回目はまとめない。間隔ちょうどはまとめる
#[test]
fn mou_r_16_interval_boundary() {
    let run = Run::started().double_click_spec(500, 4, 4).mouse_down(Left);
    let first = run.now;
    let within = run.mouse_up(Left).wait(499 - 1).mouse_down(Left);
    assert_eq!(within.now - first, 500);
    assert_eq!(within.texts(), strs(&["左ダブルクリック"]));
    let past = Run::started()
        .double_click_spec(500, 4, 4)
        .click(Left)
        .wait(500)
        .mouse_down(Left);
    assert_eq!(past.texts(), strs(&["左クリック", "左クリック"]));
}

// MOU-R-16（境界）：位置が許容範囲を外れた 2 回目はまとめない（矩形は 1 回目を中心とする幅・高さ）
#[test]
fn mou_r_16_position_boundary() {
    let run = || {
        Run::started()
            .double_click_spec(500, 4, 6)
            .mouse_down_at(Left, 10, 10)
            .mouse_up(Left)
    };
    assert_eq!(
        run().mouse_down_at(Left, 12, 13).texts(),
        strs(&["左ダブルクリック"])
    );
    assert_eq!(
        run().mouse_down_at(Left, 8, 7).texts(),
        strs(&["左ダブルクリック"])
    );
    assert_eq!(
        run().mouse_down_at(Left, 13, 10).texts(),
        strs(&["左クリック", "左クリック"])
    );
    assert_eq!(
        run().mouse_down_at(Left, 10, 14).texts(),
        strs(&["左クリック", "左クリック"])
    );
}

// MOU-R-16（例外）：別のボタンを挟むとまとめない
#[test]
fn mou_r_16_other_button_between_breaks_double() {
    let run = Run::started().click(Left).click(Right).mouse_down(Left);
    assert_eq!(
        run.texts(),
        strs(&["左クリック", "右クリック", "左クリック"])
    );
}

// MOU-R-16, MOU-INV-3, MOU-INV-12（例外）：修飾キーが違う 2 回目はまとめない
#[test]
fn mou_r_16_different_modifiers_do_not_merge() {
    let run = Run::started().click(Left).press(CTRL).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左クリック", "Ctrl + 左クリック"]));
}

// MOU-R-16, MOU-R-5：修飾キーが同じならダブルクリックにまとめる
#[test]
fn mou_r_16_same_modifiers_merge() {
    let run = Run::started().press(CTRL).click(Left).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["Ctrl + 左ダブルクリック"]));
}

// MOU-R-16（境界）：3 回目は新しい 1 回目になり、4 回目はその 3 回目を置き換える
#[test]
fn mou_r_16_third_press_starts_new_click() {
    let run = Run::started().click(Left).click(Left).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左ダブルクリック", "左クリック"]));
    let run = run.mouse_up(Left).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左ダブルクリック", "左ダブルクリック"]));
}

// MOU-R-16, MOU-R-15（例外）：1 回目のラベルが押し出された後の 2 回目はダブルクリックを新しく加える
#[test]
fn mou_r_16_double_after_first_label_pushed_out_is_added() {
    let run = Run::started().click(Left).fill(5);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "5"]));
    let run = run.mouse_down(Left);
    assert_eq!(run.texts(), strs(&["2", "3", "4", "5", "左ダブルクリック"]));
}

// MOU-R-16（暫定、Q-MOU-13）：X1・X2 はダブルクリックにまとめない
#[test]
fn mou_r_16_q_mou_13_x_buttons_are_not_merged() {
    let run = Run::started().click(X1).mouse_down(X1);
    assert_eq!(run.texts(), strs(&["戻る", "戻る"]));
}

// MOU-R-16：判定の値は Shell が渡した Windows の設定に従う（構成 5.2 の System）
#[test]
fn mou_r_16_uses_spec_from_system() {
    let run = Run::started()
        .double_click_spec(200, 4, 4)
        .click(Left)
        .wait(300)
        .mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左クリック", "左クリック"]));
}

// MOU-R-6, MOU-INV-6：表示停止中は表示しない
#[test]
fn mou_r_6_nothing_is_shown_while_stopped() {
    let run = Run::started()
        .toggle_pause()
        .click(Left)
        .wheel(WheelDirection::Up);
    assert!(run.texts().is_empty());
}

// MOU-R-6, MOU-INV-6：押下中に表示停止に入るとラベルはすべて取り除かれる
#[test]
fn mou_r_6_entering_stop_removes_labels() {
    let run = Run::started().mouse_down(Left).toggle_pause();
    assert!(run.texts().is_empty());
}

// MOU-R-6, MOU-R-13, MOU-INV-9（例外）：表示停止の解除後に前の押下の「離した」通知が来てもラベルは作られない
#[test]
fn mou_r_13_release_after_stop_is_ignored() {
    let run = Run::started()
        .mouse_down(Left)
        .toggle_pause()
        .toggle_pause()
        .snapshot_with([], [Left])
        .mouse_up(Left);
    assert!(run.texts().is_empty());
}

// MOU-R-6, MOU-R-16, MOU-INV-6（例外）：表示停止をまたいだ 2 回目はダブルクリックにしない
#[test]
fn mou_r_16_click_across_stop_is_not_double() {
    let run = Run::started()
        .click(Left)
        .toggle_pause()
        .resume()
        .mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左クリック"]));
}

// MOU-R-16, ADR-0006 の 5（例外）：取りこぼしをまたいだ 2 回目はダブルクリックにしない
#[test]
fn mou_r_16_click_across_input_lost_is_not_double() {
    let run = Run::started()
        .click(Left)
        .lose_input()
        .snapshot([])
        .mouse_down(Left);
    assert_eq!(run.texts(), strs(&["左クリック", "左クリック"]));
}

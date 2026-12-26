//! F1 キー入力の表示のシナリオ（key-display.md）。
//! Background：表示停止していない（起動して押下の一覧が届いた後）。Caps Lock はオフ（入力される文字で表す）。

mod common;

use common::*;
use jockey_app::{FunctionKey, Key, MainKey, NamedKey};

// KEY-R-1, KEY-R-2：通常キーを押すと入力される文字またはキー名が表示される
#[test]
fn key_r_1_key_r_2_main_key_shows_typed_char_or_key_name() {
    let f1 = Key::Main(MainKey::Function(FunctionKey::new(1).unwrap()));
    let cases: [(Key, Option<char>, &str); 6] = [
        (ch('A'), Some('a'), "a"),
        (ch('1'), Some('1'), "1"),
        (ENTER, Some('\r'), "Enter"),
        (named(NamedKey::Space), Some(' '), "Space"),
        (f1, None, "F1"),
        (named(NamedKey::ArrowLeft), None, "←"),
    ];
    for (key, typed, shown) in cases {
        let run = Run::started().down(key, typed).up(key);
        assert_eq!(run.texts(), strs(&[shown]), "{shown}");
    }
}

// KEY-R-2：IME オンでも変換結果ではなくキーを表示する（Shell は IME を通さない文字を渡す）
#[test]
fn key_r_2_ime_on_shows_keys_not_conversion() {
    let run = Run::started().tap_char(ch('K'), 'k').tap_char(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["k", "a"]));
}

// KEY-R-3：同じキーを続けて押すと回数分表示される
#[test]
fn key_r_3_same_key_repeated_shows_each() {
    let run = Run::started()
        .tap_char(ch('A'), 'a')
        .tap_char(ch('A'), 'a')
        .tap_char(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["a", "a", "a"]));
}

// KEY-R-4：修飾キーと通常キーを 1 項目で表示する
#[test]
fn key_r_4_modifier_and_key_make_one_item() {
    let run = Run::started()
        .press(CTRL)
        .type_down(ch('C'), '\u{3}')
        .up(ch('C'))
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + C"]));
}

// KEY-R-4, KEY-INV-3, KEY-INV-16：Shift だけを伴う文字キーは入力される文字で表示する
#[test]
fn key_r_4_shift_only_shows_typed_char() {
    let shift_a = Run::started().press(SHIFT).tap_char(ch('A'), 'A').up(SHIFT);
    assert_eq!(shift_a.texts(), strs(&["A"]));
    let shift_1 = Run::started().press(SHIFT).tap_char(ch('1'), '!').up(SHIFT);
    assert_eq!(shift_1.texts(), strs(&["!"]));
    let shift_enter = Run::started().press(SHIFT).tap(ENTER).up(SHIFT);
    assert_eq!(shift_enter.texts(), strs(&["Shift + Enter"]));
    let ctrl_shift_s = Run::started()
        .press(CTRL)
        .press(SHIFT)
        .tap_char(ch('S'), '\u{13}')
        .up(SHIFT)
        .up(CTRL);
    assert_eq!(ctrl_shift_s.texts(), strs(&["Ctrl + Shift + S"]));
}

// KEY-R-1, KEY-R-2, KEY-R-4, KEY-INV-16：Caps Lock がオンのときも入力される文字で表示する（組み合わせはキー名のまま）
#[test]
fn key_r_4_caps_lock_on_follows_typed_char() {
    let a = Run::started().tap_char(ch('A'), 'A');
    assert_eq!(a.texts(), strs(&["A"]));
    let shift_a = Run::started().press(SHIFT).tap_char(ch('A'), 'a').up(SHIFT);
    assert_eq!(shift_a.texts(), strs(&["a"]));
    let ctrl_c = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), '\u{3}')
        .up(CTRL);
    assert_eq!(ctrl_c.texts(), strs(&["Ctrl + C"]));
}

// KEY-R-5, KEY-INV-4：修飾キーの並びは押した順によらない
#[test]
fn key_r_5_modifier_order_is_fixed() {
    let ctrl_first = Run::started()
        .press(CTRL)
        .press(SHIFT)
        .tap_char(ch('S'), 's');
    let shift_first = Run::started()
        .press(SHIFT)
        .press(CTRL)
        .tap_char(ch('S'), 's');
    let all = Run::started()
        .press(WIN)
        .press(ALT)
        .press(SHIFT)
        .press(CTRL)
        .tap_char(ch('A'), 'a');
    assert_eq!(ctrl_first.texts(), strs(&["Ctrl + Shift + S"]));
    assert_eq!(shift_first.texts(), strs(&["Ctrl + Shift + S"]));
    assert_eq!(all.texts(), strs(&["Ctrl + Shift + Alt + Win + A"]));
}

// KEY-R-19：左右の修飾キーは区別しない
#[test]
fn key_r_19_left_and_right_modifiers_are_the_same() {
    let run = Run::started()
        .press(CTRL)
        .press(RIGHT_CTRL)
        .up(CTRL)
        .tap_char(ch('C'), 'c')
        .up(RIGHT_CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + C"]));
}

// KEY-R-6：修飾キーを押したまま別のキーを押すと別の項目になる
#[test]
fn key_r_6_each_key_under_modifier_is_new_item() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .tap_char(ch('V'), 'v')
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + V"]));
}

// KEY-R-7：組み合わせ後に足した修飾キーは次の組み合わせに入る
#[test]
fn key_r_7_added_modifier_joins_next_combo() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .press(SHIFT)
        .tap_char(ch('V'), 'v')
        .up(SHIFT)
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + Shift + V"]));
}

// KEY-R-7：組み合わせ後に一部を離すと残りの修飾キーで組み合わせる
#[test]
fn key_r_7_partial_release_uses_remaining_modifiers() {
    let run = Run::started()
        .press(CTRL)
        .press(SHIFT)
        .tap_char(ch('S'), 's')
        .up(SHIFT)
        .tap_char(ch('P'), 'p')
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift + S", "Ctrl + P"]));
}

// KEY-R-7, KEY-INV-7：組み合わせ後に修飾キーを足して離しても単独押しは出ない（暫定、Q-KEY-6）
#[test]
fn key_r_7_modifier_added_after_combo_is_not_shown_alone() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .press(SHIFT)
        .up(SHIFT)
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + C"]));
}

// KEY-R-8, APR-R-15, APR-SC-40：修飾キーを押した瞬間に修飾キーを表示し、押している間は消え始めず、離した時点から数える
#[test]
fn key_r_8_modifier_shows_on_press_and_counts_from_release() {
    let held = Run::started().press(WIN);
    assert_eq!(held.texts(), strs(&["Win"]));
    let held = held.wait(10_000);
    assert_eq!(held.opacities(), [1.0]);
    assert_eq!(
        held.texts(),
        strs(&["Win 10.0秒"]),
        "修飾キー単独にも秒数（Q-KEY-13）"
    );
    assert_eq!(held.deadline(), Some(held.now + 100), "秒数の期限だけ");
    let released = held.up(WIN);
    assert_eq!(released.deadline(), Some(released.now + 2000));
}

// KEY-R-8：修飾キー単独の項目は続けて押した通常キーとの組み合わせに置き換わる
#[test]
fn key_r_8_modifier_item_is_replaced_by_combo() {
    let run = Run::started().press(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl"]));
    let run = run.type_down(ch('C'), 'c');
    assert_eq!(run.texts(), strs(&["Ctrl + C"]));
}

// KEY-R-8, KEY-R-4：Shift の単独の項目は入力される文字に置き換わる
#[test]
fn key_r_8_shift_item_is_replaced_by_typed_char() {
    let run = Run::started().press(SHIFT).type_down(ch('A'), 'A');
    assert_eq!(run.texts(), strs(&["A"]));
}

// KEY-R-9：修飾キーを足すと同じ項目の表記が更新される
#[test]
fn key_r_9_added_modifier_updates_same_item() {
    let run = Run::started().press(CTRL).press(SHIFT);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift"]));
}

// KEY-R-9, KEY-INV-8：修飾キーの一部を先に離しても項目は増えず表記も変わらない（暫定、Q-KEY-5）
#[test]
fn key_r_9_partial_release_keeps_item_and_label() {
    let run = Run::started().press(CTRL).press(SHIFT);
    let shift_pressed = run.now;
    let run = run.up(SHIFT);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift"]));
    assert_eq!(
        run.deadline(),
        Some(shift_pressed + 1000),
        "長押しの秒数の期限だけで、まだ表示時間を数えていない"
    );
    let run = run.up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift"]));
    assert_eq!(run.deadline(), Some(run.now + 2000));
}

// KEY-R-10：修飾キー単独の項目が出ている間のマウス操作でその項目が消える
#[test]
fn key_r_10_mouse_removes_modifier_item() {
    use jockey_app::MouseButton::Left;
    let run = Run::started().press(CTRL).mouse_down(Left);
    assert_eq!(run.texts(), strs(&["Ctrl + 左クリック"]));
    let run = run.mouse_up(Left).up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + 左クリック"]));
}

// KEY-R-10, KEY-R-13, KEY-INV-14：修飾キー単独の項目を消してから F2 がラベルを足すので他の項目は押し出されない
#[test]
fn key_r_10_removing_modifier_item_first_keeps_other_items() {
    use jockey_app::MouseButton::Left;
    let run = Run::started().fill(4).press(CTRL);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "Ctrl"]));
    let run = run.mouse_down(Left);
    assert_eq!(
        run.texts(),
        strs(&["1", "2", "3", "4", "Ctrl + 左クリック"])
    );
}

// KEY-R-10, KEY-R-7：修飾キーを押したままマウス操作の後に押した通常キーは新しい組み合わせになる
#[test]
fn key_r_10_key_after_mouse_is_new_combo() {
    use jockey_app::MouseButton::Left;
    let run = Run::started()
        .press(CTRL)
        .click(Left)
        .tap_char(ch('C'), 'c')
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + 左クリック", "Ctrl + C"]));
}

// KEY-R-11, KEY-INV-5：オートリピートの押下は項目を増やさない
#[test]
fn key_inv_5_auto_repeat_adds_nothing() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .press(ARROW_RIGHT)
        .press(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["→"]));
    // オートリピートで起点を変えない（Ctrl を押してから 1.0 秒、オートリピートからは 0.999 秒）
    let run = Run::started().press(CTRL).press(CTRL).wait(999);
    assert_eq!(run.texts(), strs(&["Ctrl 1.0秒"]));
}

// 長押しのしきい値は 1.0 秒、秒数の表記は「1.2秒」（Q-6 で決定）。`wait(ms)` は押してからの経過をちょうど ms 進める。

// KEY-R-11, KEY-INV-10：長押しで項目は増えず押している秒数が数え上がる
#[test]
fn key_r_11_hold_counts_up_seconds_in_one_item() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .wait(299)
        .press(ARROW_RIGHT)
        .wait(900);
    assert_eq!(run.texts(), strs(&["→ 1.2秒"]));
    assert_eq!(run.opacities(), [1.0], "押している間は消え始めない");
    let run = run.wait(500);
    assert_eq!(run.texts(), strs(&["→ 1.7秒"]));
}

// KEY-R-11, KEY-R-12, KEY-INV-15, APR-R-16：離すと秒数はその時点で止まり、離した時点から表示時間を数える
#[test]
fn key_r_11_release_freezes_seconds_and_starts_display_time() {
    let run = Run::started().press(ARROW_RIGHT).wait(1199).up(ARROW_RIGHT);
    let released = run.now;
    assert_eq!(run.texts(), strs(&["→ 1.2秒"]));
    assert_eq!(run.deadline(), Some(released + 2000));
    let run = run.wait(2200);
    assert_eq!(run.texts(), strs(&["→ 1.2秒"]), "消えるまで変わらない");
}

// KEY-R-11（境界）：しきい値が経つ前に離せば秒数を添えない
#[test]
fn key_r_11_release_before_threshold_adds_no_seconds() {
    let run = Run::started().press(ARROW_RIGHT).wait(299).up(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["→"]));
    assert_eq!(run.wait(1000).texts(), strs(&["→"]));
}

// KEY-R-11（境界）：しきい値ちょうどで秒数を添え始める
#[test]
fn key_r_11_seconds_start_exactly_at_threshold() {
    let run = Run::started().press(ARROW_RIGHT).wait(999);
    assert_eq!(run.texts(), strs(&["→"]));
    assert_eq!(run.wait(1).texts(), strs(&["→ 1.0秒"]));
}

// KEY-R-11, KEY-INV-15（例外）：しきい値の前にオートリピートが届いても秒数は添えない
#[test]
fn key_r_11_auto_repeat_before_threshold_adds_no_seconds() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .wait(200)
        .press(ARROW_RIGHT)
        .wait(150)
        .press(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["→"]));
}

// KEY-R-11（境界）：修飾キー単独の項目を置き換えた組み合わせは通常キーを押した時刻から数える
#[test]
fn key_r_11_combo_counts_from_main_key_press() {
    let run = Run::started()
        .press(CTRL)
        .wait(999)
        .type_down(ch('Z'), '\u{1a}')
        .wait(1200);
    assert_eq!(run.texts(), strs(&["Ctrl + Z 1.2秒"]));
}

// KEY-R-11（Q-KEY-13 で決定）：修飾キー単独の項目にも秒数を添え、離すと止まる
#[test]
fn key_r_11_modifier_only_item_counts_seconds() {
    let run = Run::started().press(CTRL).wait(500).press(CTRL).wait(499);
    assert_eq!(run.texts(), strs(&["Ctrl 1.0秒"]));
    assert_eq!(run.deadline(), Some(run.now + 100));
    let run = run.up(CTRL);
    let released = run.now;
    assert_eq!(run.deadline(), Some(released + 2000));
    assert_eq!(
        run.wait(1000).texts(),
        strs(&["Ctrl 1.0秒"]),
        "離した時点で止まる"
    );
}

// KEY-R-11（境界：修飾キー単独の長押しのしきい値の直前）：しきい値の前に離せば秒数を添えない
#[test]
fn key_r_11_modifier_released_before_threshold_has_no_seconds() {
    let run = Run::started().press(CTRL).wait(900).up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl"]));
    let run = Run::started().press(CTRL).wait(999);
    assert_eq!(run.texts(), strs(&["Ctrl"]));
    assert_eq!(run.wait(1).texts(), strs(&["Ctrl 1.0秒"]));
}

// KEY-R-9, KEY-R-11（境界）：修飾キー単独の項目に修飾キーを足すと秒数を数え直す
#[test]
fn key_r_9_added_modifier_restarts_seconds() {
    let run = Run::started().press(CTRL).wait(1500);
    assert_eq!(run.texts(), strs(&["Ctrl 1.5秒"]));
    let run = run.press(SHIFT);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift"]));
    let run = run.wait(999);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift"]));
    assert_eq!(run.wait(1).texts(), strs(&["Ctrl + Shift 1.0秒"]));
}

// KEY-R-11、構成 7 節：押下中は、しきい値と、その後の 0.1 秒ごとに描き直しの期限を持つ
#[test]
fn key_r_11_held_item_schedules_redraw_each_tenth() {
    let run = Run::started().press(ARROW_RIGHT);
    let pressed = run.now;
    assert_eq!(run.deadline(), Some(pressed + 1000));
    let run = run.wait(1000);
    assert_eq!(run.deadline(), Some(pressed + 1100));
    let run = run.wait(50);
    assert_eq!(run.deadline(), Some(pressed + 1100));
}

// KEY-R-12, APR-R-15, APR-SC-22, APR-SC-25：離してから表示時間が経つと消え始め、フェードアウトが終わると消える
#[test]
fn key_r_12_fades_after_display_time_then_disappears() {
    let run = Run::started().tap_char(ch('A'), 'a');
    let released_at = run.now;
    let run = run.wait(1999);
    assert_eq!(run.opacities(), [1.0], "表示時間が経つ前は表示されたまま");
    let run = run.wait(151);
    assert_eq!(run.now - released_at, 2150);
    assert_eq!(run.opacities(), [0.5]);
    let run = run.wait(150);
    assert!(run.texts().is_empty());
    assert_eq!(run.deadline(), None);
}

// KEY-R-12：修飾キーを押したままでも通常キーを離せば数え始める
#[test]
fn key_r_12_combo_counts_from_main_key_release() {
    let run = Run::started().press(CTRL).tap_char(ch('C'), 'c');
    let released = run.now;
    let run = run.wait(2150);
    assert_eq!(run.texts()[0], "Ctrl + C");
    assert_eq!(run.opacities()[0], 0.5, "C を離した時点から数える");
    assert_eq!(run.now - released, 2150);
}

// KEY-R-13：上限ちょうどになるまでは何も消えない
#[test]
fn key_r_13_up_to_capacity_nothing_is_removed() {
    let run = Run::started().fill(4).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// KEY-R-13：上限を超えると最も古い項目がすぐ消える
#[test]
fn key_r_13_over_capacity_removes_oldest() {
    let run = Run::started().fill(5).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["2", "3", "4", "5", "b"]));
}

// KEY-R-13：マウスのラベルもキーの項目と同じ上限に数える
#[test]
fn key_r_13_mouse_label_shares_capacity() {
    let run = Run::started()
        .click(jockey_app::MouseButton::Left)
        .fill(4)
        .tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// KEY-R-13：フェードアウト中の項目も上限に数える
#[test]
fn key_r_13_fading_item_counts() {
    let run = Run::started().tap_char(ch('A'), 'a').wait(2100).fill(4);
    assert!(run.opacities()[0] < 1.0, "最も古い項目がフェードアウト中");
    let run = run.tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// KEY-R-13, KEY-R-11：押下中の項目も上限超過で押し出され、押し続けても戻らない
#[test]
fn key_r_13_pushed_out_held_item_never_returns() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .fill(4)
        .tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
    let run = run.press(ARROW_RIGHT).up(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "b"]));
}

// KEY-R-20, OV-R-9, APR-R-32, APR-SC-66：R1 では 1 項目 1 行で縦に並ぶ（Frame は古い順に 1 項目ずつ持つ）
#[test]
fn key_r_20_items_are_listed_oldest_first() {
    let run = Run::started()
        .tap_char(ch('A'), 'a')
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .up(CTRL)
        .press(ARROW_RIGHT)
        .wait(1200)
        .up(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["a", "Ctrl + C", "→ 1.2秒"]));
}

// KEY-R-14：日本語キーボード固有キーを表示する
#[test]
fn key_r_14_japanese_keys() {
    let cases = [
        (NamedKey::HankakuZenkaku, "半角/全角"),
        (NamedKey::Henkan, "変換"),
        (NamedKey::Muhenkan, "無変換"),
        (NamedKey::KatakanaHiragana, "カタカナ/ひらがな"),
    ];
    for (key, shown) in cases {
        assert_eq!(Run::started().tap(named(key)).texts(), strs(&[shown]));
    }
}

// KEY-R-18：押下を受け取っていないキーの離すは無視する
#[test]
fn key_r_18_release_of_key_pressed_before_launch_is_ignored() {
    let run = Run::launched().snapshot([ch('A')]).up(ch('A'));
    assert!(run.texts().is_empty());
}

// KEY-R-18：押下を受け取っていないキーのオートリピートは表示しない。離してから押せば表示する
#[test]
fn key_r_18_auto_repeat_of_key_pressed_before_launch_is_ignored() {
    let run = Run::launched()
        .snapshot([ch('A')])
        .type_down(ch('A'), 'a')
        .type_down(ch('A'), 'a');
    assert!(run.texts().is_empty());
    let run = run.up(ch('A')).type_down(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["a"]));
}

// KEY-R-18, KEY-INV-9：押下を受け取っていない修飾キーは F2 が読む修飾キーに入らない
#[test]
fn key_inv_9_modifier_held_before_launch_is_not_combined() {
    let run = Run::launched()
        .snapshot([CTRL])
        .press(CTRL)
        .click(jockey_app::MouseButton::Left)
        .up(CTRL);
    assert_eq!(run.texts(), strs(&["左クリック"]));
}

// KEY-R-15：表示停止に入るとすべての項目が消える
#[test]
fn key_r_15_entering_stop_removes_all_items() {
    let run = Run::started().tap_char(ch('A'), 'a').press(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["a", "→"]));
    let run = run.toggle_pause();
    assert!(run.texts().is_empty());
    assert_eq!(run.deadline(), None);
}

// KEY-R-15, KEY-INV-11（例外）：表示停止中は表示しない
#[test]
fn key_r_15_nothing_is_shown_while_stopped() {
    let run = Run::started().toggle_pause().tap_char(ch('A'), 'a');
    assert!(run.texts().is_empty());
}

// KEY-R-15, KEY-R-18（境界）：表示停止をまたいで押していた修飾キーは表示しない
#[test]
fn key_r_18_modifier_held_across_stop_is_not_shown() {
    let run = Run::started()
        .press(CTRL)
        .toggle_pause()
        .toggle_pause()
        .snapshot([CTRL])
        .up(CTRL);
    assert!(run.texts().is_empty());
    let run = run.click(jockey_app::MouseButton::Left);
    assert_eq!(
        run.texts(),
        strs(&["左クリック"]),
        "F2 が読む押下中の修飾キーは空"
    );
}

// KEY-R-15, KEY-R-18（境界）：表示停止中に押し、解除後に離したキーは表示しない
#[test]
fn key_r_18_key_pressed_while_stopped_is_not_shown() {
    let run = Run::started()
        .toggle_pause()
        .type_down(ch('A'), 'a')
        .toggle_pause()
        .snapshot([ch('A')])
        .up(ch('A'));
    assert!(run.texts().is_empty());
}

// KEY-R-15, KEY-R-18（境界。OV-R-7）：表示停止をまたいで押し続けたキーのオートリピートは表示しない
#[test]
fn key_r_18_auto_repeat_across_stop_is_not_shown() {
    let run = Run::started()
        .type_down(ch('A'), 'a')
        .toggle_pause()
        .toggle_pause()
        .type_down(ch('A'), 'a')
        .snapshot([ch('A')])
        .type_down(ch('A'), 'a')
        .type_down(ch('A'), 'a');
    assert!(run.texts().is_empty());
}

// KEY-R-21：長押し中の項目に別のキーを足すと 1 項目にまとまる（秒数は消える）
#[test]
fn key_r_21_key_added_to_long_held_item_merges() {
    let a_then_b = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b');
    assert_eq!(a_then_b.texts(), strs(&["A + B"]));
    let b_then_a = Run::started()
        .type_down(ch('B'), 'b')
        .wait(1200)
        .type_down(ch('A'), 'a');
    assert_eq!(b_then_a.texts(), strs(&["B + A"]), "押した順");
    let ctrl_a_then_b = Run::started()
        .press(CTRL)
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b');
    assert_eq!(ctrl_a_then_b.texts(), strs(&["Ctrl + A + B"]));
    let a_then_ctrl = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .press(CTRL);
    assert_eq!(
        a_then_ctrl.texts(),
        strs(&["Ctrl + A"]),
        "「Ctrl」の単独の項目は出ない"
    );
    // Shift だけを伴う文字キーは入力される文字（KEY-R-4）
    let a_then_shift = Run::started()
        .type_down_both(ch('A'), 'a', 'A')
        .wait(1200)
        .press(SHIFT);
    assert_eq!(a_then_shift.texts(), strs(&["A"]));
}

// KEY-R-21, KEY-R-11：まとめた項目の秒数は足したキーを押した時刻から数える
#[test]
fn key_r_21_merged_item_counts_from_added_key() {
    let run = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b');
    let b_pressed = run.now;
    let run = run.wait(900);
    assert_eq!(run.texts(), strs(&["A + B"]));
    assert_eq!(run.deadline(), Some(b_pressed + 1000));
    assert_eq!(run.wait(100).texts(), strs(&["A + B 1.0秒"]));
}

// KEY-R-21（境界）：しきい値ちょうどで足すとまとまり、直前に足すと別の項目になる（KEY-INV-18）
#[test]
fn key_r_21_merges_from_threshold_exactly() {
    let exactly = Run::started()
        .type_down(ch('A'), 'a')
        .wait(999)
        .type_down(ch('B'), 'b');
    assert_eq!(exactly.texts(), strs(&["A + B"]));
    for before in [899, 998] {
        let run = Run::started()
            .type_down(ch('A'), 'a')
            .wait(before)
            .type_down(ch('B'), 'b');
        assert_eq!(run.texts(), strs(&["a", "b"]), "{before}");
    }
}

// KEY-R-21（例外）：速く打ったときの重なりはまとめない
#[test]
fn key_r_21_fast_overlap_is_not_merged() {
    let run = Run::started()
        .type_down(ch('A'), 'a')
        .type_down(ch('B'), 'b')
        .up(ch('A'))
        .up(ch('B'));
    assert_eq!(run.texts(), strs(&["a", "b"]));
}

// KEY-R-21：まとめた項目が長押しになればさらに足す（3 つ以上の同時押し）
#[test]
fn key_r_21_three_keys_merge() {
    let run = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b')
        .wait(1100)
        .type_down(ch('C'), 'c');
    assert_eq!(run.texts(), strs(&["A + B + C"]));
}

// KEY-R-21（境界）：まとめた項目は表示列の最後に置く
#[test]
fn key_r_21_merged_item_goes_last() {
    let run = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .click(jockey_app::MouseButton::Left)
        .type_down(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["左クリック", "A + B"]));
}

// KEY-R-21, KEY-R-13（例外）：長押し中の項目が押し出された後に押したキーは別の項目になる
#[test]
fn key_r_21_no_merge_into_pushed_out_item() {
    let run = Run::started().type_down(ch('A'), 'a');
    let a_pressed = run.now;
    let run = run.fill(5);
    assert_eq!(run.texts(), strs(&["1", "2", "3", "4", "5"]));
    let until_1200 = a_pressed + 1199 - run.now;
    let run = run.wait(until_1200).type_down(ch('B'), 'b');
    assert_eq!(run.now - a_pressed, 1200);
    assert_eq!(run.texts(), strs(&["2", "3", "4", "5", "b"]));
}

// KEY-R-22, KEY-INV-20：組み合わせから通常キーを離して修飾キーを押し続けると、時間の経過だけで新しい項目になる
#[test]
fn key_r_22_leftover_modifier_becomes_new_item() {
    let run = Run::started().press(CTRL).tap_char(ch('S'), 's');
    let released = run.now;
    assert_eq!(run.deadline(), Some(released + 1000), "残ったキーの期限");
    // 残ったキーのオートリピートは起点を変えない（KEY-R-11）
    let run = run.wait(300).press(CTRL).wait(698);
    assert_eq!(run.texts(), strs(&["Ctrl + S"]));
    let run = run.wait(1);
    assert_eq!(run.now - released, 1000);
    assert_eq!(run.texts(), strs(&["Ctrl + S", "Ctrl 1.0秒"]));
    assert_eq!(run.wait(500).texts(), strs(&["Ctrl + S", "Ctrl 1.5秒"]));
}

// KEY-R-22, KEY-INV-20, OV-R-7：残ったキーの待ちの間に取りこぼしたら、一覧が届く前でも待ちをやめる
#[test]
fn key_r_22_key_inv_20_input_lost_cancels_leftover_wait() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('S'), 's')
        .wait(300)
        .lose_input();
    let run = run.wait(1500);
    assert_eq!(run.texts(), strs(&["Ctrl + S"]));
}

// KEY-R-22, KEY-INV-20（境界）：残った修飾キーをしきい値の前に離せば何も足さない
#[test]
fn key_r_22_leftover_released_before_threshold_adds_nothing() {
    for before in [899, 998] {
        let run = Run::started()
            .press(CTRL)
            .tap_char(ch('S'), 's')
            .wait(before)
            .up(CTRL)
            .wait(1000);
        assert_eq!(run.texts(), strs(&["Ctrl + S"]), "{before}");
        assert_eq!(run.deadline(), Some(run.now + 1000 - before - 1));
    }
}

// KEY-R-22, KEY-R-12, KEY-INV-19：組み合わせから修飾キーを離して通常キーを押し続けると新しい項目になる
#[test]
fn key_r_22_leftover_main_key_becomes_new_item() {
    let run = Run::started()
        .press(CTRL)
        .type_down(ch('Z'), 'z')
        .wait(1300)
        .up(CTRL);
    let released = run.now;
    assert_eq!(run.texts(), strs(&["Ctrl + Z 1.3秒"]));
    let run = run.wait(1000);
    assert_eq!(run.texts(), strs(&["Ctrl + Z 1.3秒", "z 1.0秒"]));
    let run = run.wait(1150);
    assert_eq!(run.now - released, 2150);
    assert_eq!(run.opacities(), [0.5, 1.0], "Ctrl を離した時点から数える");
}

// KEY-R-22：同時押しの一部を離して残りを押し続けると残りのキーの項目になる
#[test]
fn key_r_22_leftover_of_chord() {
    let a_b = Run::started()
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b')
        .wait(1300)
        .up(ch('B'))
        .wait(1000);
    assert_eq!(a_b.texts(), strs(&["A + B 1.3秒", "a 1.0秒"]));
    let ctrl_a_b = Run::started()
        .press(CTRL)
        .type_down(ch('A'), 'a')
        .wait(1200)
        .type_down(ch('B'), 'b')
        .wait(1300)
        .up(ch('B'))
        .wait(1000);
    assert_eq!(
        ctrl_a_b.texts(),
        strs(&["Ctrl + A + B 1.3秒", "Ctrl + A 1.0秒"])
    );
}

// KEY-R-22（Shift だけを伴う文字）：Shift を離して文字キーを押し続けると、Shift なしの文字の項目になる
#[test]
fn key_r_22_leftover_after_shift_release_uses_plain_char() {
    let run = Run::started()
        .press(SHIFT)
        .type_down_both(ch('A'), 'a', 'A')
        .wait(1200)
        .up(SHIFT)
        .wait(1000);
    assert_eq!(run.texts(), strs(&["A 1.2秒", "a 1.0秒"]));
}

// KEY-R-22, KEY-R-8：残った修飾キーの項目は次の通常キーで組み合わせに置き換わる
#[test]
fn key_r_22_leftover_modifier_item_is_replaced_by_combo() {
    let run = Run::started().press(CTRL).tap_char(ch('C'), 'c').wait(1000);
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl 1.0秒"]));
    let run = run.wait(499).type_down(ch('V'), 'v');
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + V"]));
}

// KEY-R-22（例外）：残った修飾キーのしきい値の前に通常キーを押すと残りの項目は出ない
#[test]
fn key_r_22_key_before_threshold_cancels_leftover() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .wait(299)
        .tap_char(ch('V'), 'v')
        .up(CTRL)
        .wait(1000);
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + V"]));
}

// KEY-R-22（例外）：残った修飾キーが他の押下中の項目に含まれていれば出さない
#[test]
fn key_r_22_leftover_shown_in_other_held_item_is_not_added() {
    let run = Run::started()
        .press(CTRL)
        .type_down(ch('C'), 'c')
        .type_down(ch('V'), 'v')
        .up(ch('C'))
        .wait(1000);
    // 残ったキーの項目（「Ctrl 1.0秒」）は足されない。押し続けている「Ctrl + V」には秒数が添う
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + V 1.0秒"]));
}

// KEY-R-10, KEY-R-22（例外。暫定、Q-KEY-17）：修飾キーを押したままのマウス操作の後に押し続けても F1 は項目を足さない
#[test]
fn key_r_22_no_leftover_after_modifier_and_mouse() {
    use jockey_app::MouseButton::Left;
    let run = Run::started().press(CTRL).click(Left).wait(1500).up(CTRL);
    assert_eq!(run.texts(), strs(&["Ctrl + 左クリック"]));
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .click(Left)
        .wait(1500);
    assert_eq!(run.texts(), strs(&["Ctrl + C", "Ctrl + 左クリック"]));
}

// KEY-R-7, KEY-R-22（境界。数え直しは暫定、Q-KEY-6）：組み合わせ後に足した修飾キーごと押し続けると残りのキーの項目になる
#[test]
fn key_r_22_modifier_added_while_waiting_restarts_and_joins() {
    let run = Run::started()
        .press(CTRL)
        .tap_char(ch('C'), 'c')
        .wait(300)
        .press(SHIFT)
        .wait(999);
    assert_eq!(run.texts(), strs(&["Ctrl + C"]));
    assert_eq!(
        run.wait(1).texts(),
        strs(&["Ctrl + C", "Ctrl + Shift 1.0秒"])
    );
}

// KEY-R-9, KEY-R-22（暫定、Q-KEY-16）：修飾キーだけの項目は一部を離しても押下中のまま秒数を数え続ける
#[test]
fn key_r_22_does_not_apply_to_modifier_only_item() {
    let run = Run::started().press(CTRL).press(SHIFT).up(SHIFT).wait(1000);
    assert_eq!(run.texts(), strs(&["Ctrl + Shift 1.0秒"]));
}

// KEY-R-23, KEY-R-8：修飾キーを押したまま押すの届かない Tab を 3 回離すと、離すたびに組み合わせが確定する
#[test]
fn key_r_23_alt_tab_three_times_shows_each_on_release() {
    let run = Run::started().press(ALT).wait(200);
    assert_eq!(run.texts(), strs(&["Alt"]));
    let run = run.up(TAB);
    assert_eq!(
        run.texts(),
        strs(&["Alt + Tab"]),
        "修飾キー単独の項目を置き換える"
    );
    assert_eq!(
        run.deadline(),
        Some(run.now + 1000),
        "残った Alt の期限（KEY-R-22）。表示時間（2.0 秒）はそれより後"
    );
    let run = run.wait(300).up(TAB).wait(300).up(TAB).wait(300).up(ALT);
    assert_eq!(run.texts(), strs(&["Alt + Tab", "Alt + Tab", "Alt + Tab"]));
    assert_eq!(run.opacities(), [1.0, 1.0, 1.0]);
}

// KEY-R-23, KEY-INV-21：確定した項目は離した時点から表示時間を数え、秒数を添えない
#[test]
fn key_r_23_tapped_item_counts_from_release_without_seconds() {
    let run = Run::started().press(ALT).up(TAB);
    let released = run.now;
    let run = run.up(ALT).wait(1999);
    assert_eq!(run.now - released, 2000);
    assert_eq!(run.texts(), strs(&["Alt + Tab"]));
    assert_eq!(run.opacities(), [1.0]);
    assert_eq!(run.wait(150).opacities(), [0.5]);
}

// KEY-R-23, KEY-R-22：Alt を押し続けて残った Alt の項目が出た後の Tab は、その項目を置き換える
#[test]
fn key_r_23_leftover_alt_item_is_replaced_by_next_tab() {
    let run = Run::started().press(ALT).up(TAB).wait(1000);
    assert_eq!(run.texts(), strs(&["Alt + Tab", "Alt 1.0秒"]));
    let run = run.wait(500).up(TAB).up(ALT);
    assert_eq!(run.texts(), strs(&["Alt + Tab", "Alt + Tab"]));
}

// KEY-R-23：Win + Tab
#[test]
fn key_r_23_win_tab() {
    let run = Run::started().press(WIN).up(TAB).up(WIN);
    assert_eq!(run.texts(), strs(&["Win + Tab"]));
}

// KEY-R-23, KEY-INV-21（例外）：修飾キーなしで押すのない離すが来ても何も出さない
#[test]
fn key_r_23_unpressed_release_without_modifier_shows_nothing() {
    let run = Run::started().up(TAB).wait(1000);
    assert!(run.texts().is_empty());
}

// KEY-R-23, KEY-R-18（例外）：起動前から押していたキーの離すは、修飾キーを押していても表示しない
#[test]
fn key_r_23_release_of_key_pressed_before_launch_is_ignored() {
    let run = Run::launched().snapshot([TAB]).press(ALT).up(TAB).up(ALT);
    assert_eq!(run.texts(), strs(&["Alt"]));
}

// KEY-R-23, KEY-R-18（例外）：起動前から押していた修飾キーだけを押しているときの離すは表示しない
#[test]
fn key_r_23_suppressed_modifier_does_not_count() {
    let run = Run::launched().snapshot([ALT]).up(TAB);
    assert!(run.texts().is_empty());
}

// KEY-R-23, KEY-R-15（例外）：表示停止中は表示しない
#[test]
fn key_r_23_nothing_is_shown_while_stopped() {
    let run = Run::started().toggle_pause().press(ALT).up(TAB).up(ALT);
    assert!(run.texts().is_empty());
}

// KEY-R-23, KEY-R-22（例外）：残った修飾キーが他の押下中の項目に含まれていれば、残ったキーの項目は出さない
#[test]
fn key_r_23_no_leftover_when_modifier_is_shown_in_held_item() {
    let run = Run::started()
        .press(ALT)
        .type_down(ch('A'), 'a')
        .up(TAB)
        .wait(1000);
    assert_eq!(run.texts(), strs(&["Alt + A 1.0秒", "Alt + Tab"]));
}

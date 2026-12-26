//! 機能横断の決めごと（overview.md の OV-R-2・OV-R-7、構成 5.2 の取り直し待ち、ADR-0006 の 5 の取りこぼし）。

mod common;

use common::*;
use jockey_app::{Effect, Event, MouseButton, WheelDirection};

// OV-R-7：起動直後は押下の一覧を求める
#[test]
fn ov_r_7_launch_requests_pressed_snapshot() {
    assert_eq!(Run::launched().effects, [Effect::RequestPressedSnapshot]);
}

// OV-R-7：一覧が届くまでのキーの押下と離しは捨てる（構成 5.2 の ResyncState::Awaiting）
#[test]
fn ov_r_7_keys_before_snapshot_are_discarded() {
    let run = Run::launched().tap_char(ch('A'), 'a').press(CTRL);
    assert!(run.texts().is_empty());
    let run = run.snapshot([CTRL]).up(CTRL).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["b"]));
}

// OV-R-7、MOU-R-13：一覧が届くまでのボタンの押下と離しは捨て、ホイールは通す
#[test]
fn ov_r_7_buttons_before_snapshot_are_discarded_but_wheel_passes() {
    let run = Run::launched()
        .mouse_down(MouseButton::Left)
        .wheel(WheelDirection::Down);
    assert_eq!(run.texts(), strs(&["ホイール↓"]));
    let run = run.snapshot([]).mouse_up(MouseButton::Left);
    assert_eq!(run.texts(), strs(&["ホイール↓"]));
}

// OV-R-7：待ちを始める前に作った一覧は使わない
#[test]
fn ov_r_7_snapshot_older_than_launch_is_ignored() {
    let (mut engine, _) = jockey_app::Engine::new(
        jockey_app::settings_doc::Loaded::default(),
        jockey_app::Millis::from_ms(100),
    );
    engine.handle(
        Event::Pressed {
            keys: [].into_iter().collect(),
            buttons: [].into_iter().collect(),
        },
        jockey_app::Millis::from_ms(99),
    );
    engine.handle(
        Event::Key(jockey_app::KeyEvent::down(ch('A'), Some('a'), Some('A'))),
        jockey_app::Millis::from_ms(101),
    );
    assert!(
        engine
            .frame(jockey_app::Millis::from_ms(101))
            .items
            .is_empty()
    );
}

// NFR-2：見た目が変わったときだけ描き直しを求め、何もなければ期限を持たない
#[test]
fn nfr_2_redraw_only_when_display_changes() {
    let run = Run::started();
    assert_eq!(run.effects, []);
    assert_eq!(run.deadline(), None);
    let run = run.type_down(ch('A'), 'a');
    assert_eq!(run.effects, [Effect::Redraw]);
    assert_eq!(
        run.deadline(),
        Some(run.now + 1000),
        "押下中は長押しの秒数を出し始める時刻だけ（OV-R-5）"
    );
    let run = run.up(ch('A'));
    assert_eq!(run.effects, []);
    assert_eq!(run.deadline(), Some(run.now + 2000));
}

// OV-R-3, OV-R-4：表示時間 2.0 秒の後、0.3 秒のフェードの間は描き直しの期限を刻む
#[test]
fn ov_r_4_fade_schedules_redraws_until_gone() {
    let run = Run::started().tap_char(ch('A'), 'a');
    let released = run.now;
    let run = run.wait(2000);
    assert_eq!(run.effects, [Effect::Redraw]);
    assert_eq!(run.deadline(), Some(released + 2016));
    let run = run.wait(300);
    assert!(run.texts().is_empty());
    assert_eq!(run.deadline(), None);
}

// OV-R-2：表示停止中に届いた押下の一覧は使わず、解除のときに取り直す
#[test]
fn ov_r_2_snapshot_while_stopped_is_discarded() {
    let run = Run::launched().toggle_pause().snapshot([]).toggle_pause();
    assert_eq!(run.effects, [Effect::RequestPressedSnapshot]);
    let run = run.tap_char(ch('A'), 'a');
    assert!(
        run.texts().is_empty(),
        "解除後の一覧が届くまで待つ（OV-R-7）"
    );
    let run = run.snapshot([]).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["b"]));
}

// OV-R-7：解除の後、一覧が届くまでのキーとボタンは捨てる
#[test]
fn ov_r_7_input_after_resume_before_snapshot_is_discarded() {
    let run = Run::started()
        .toggle_pause()
        .toggle_pause()
        .tap_char(ch('A'), 'a')
        .click(MouseButton::Left);
    assert!(run.texts().is_empty());
}

// OV-R-7（ADR-0006 の 5）：取りこぼしを受けたら取り直し待ちに入り、押下の一覧を求める。待ちの間の押下と離しは捨てる
#[test]
fn ov_r_7_input_lost_awaits_snapshot() {
    let run = Run::started().lose_input();
    assert_eq!(run.effects, [Effect::RequestPressedSnapshot]);
    let run = run.tap_char(ch('A'), 'a').mouse_down(MouseButton::Left);
    assert!(run.texts().is_empty());
    let run = run
        .snapshot_with([], [MouseButton::Left])
        .tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["b"]));
}

// OV-R-2, OV-R-7（ADR-0006 の 5）：表示停止中の取りこぼしは、解除のときの取り直しに任せる
#[test]
fn ov_r_7_input_lost_while_stopped_does_nothing() {
    let run = Run::started().toggle_pause().lose_input();
    assert_eq!(run.effects, []);
}

// OV-R-7, KEY-R-12（ADR-0006 の 5）：取りこぼしの間に離したキーは、一覧の時刻で離したとみなす（項目は消さない）
#[test]
fn ov_r_7_key_released_while_lost_is_released_at_snapshot() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .wait(1000)
        .lose_input()
        .snapshot([]);
    assert_eq!(run.texts(), strs(&["→ 1.0秒"]));
    assert_eq!(run.deadline(), Some(run.now + 2000));
    let run = run.up(ARROW_RIGHT).press(ARROW_RIGHT);
    assert_eq!(
        run.texts(),
        strs(&["→ 1.0秒", "→"]),
        "追跡はもう空なので新しい押下になる"
    );
}

// OV-R-7, KEY-INV-6（ADR-0006 の 5）：追跡していて一覧にあるキーは押下中のまま
#[test]
fn ov_r_7_key_still_held_stays_tracked() {
    let run = Run::started()
        .press(ARROW_RIGHT)
        .lose_input()
        .snapshot([ARROW_RIGHT])
        .wait(1200);
    assert_eq!(run.texts(), strs(&["→ 1.2秒"]));
    let run = run.press(ARROW_RIGHT).up(ARROW_RIGHT);
    assert_eq!(run.texts(), strs(&["→ 1.2秒"]));
    assert_eq!(run.deadline(), Some(run.now + 2000));
}

// OV-R-7, KEY-R-18（ADR-0006 の 5）：取りこぼしの間に押したキーは、離すまで使わない
#[test]
fn ov_r_7_key_pressed_while_lost_is_suppressed() {
    let run = Run::started()
        .lose_input()
        .snapshot([ch('A')])
        .type_down(ch('A'), 'a');
    assert!(run.texts().is_empty());
    let run = run.up(ch('A')).tap_char(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["a"]));
}

// OV-R-7, KEY-R-12, KEY-INV-9（ADR-0006 の 5）：取りこぼしの間に離した修飾キーは、単独の項目を離し、F2 にも渡さない
#[test]
fn ov_r_7_modifier_released_while_lost_is_released() {
    let run = Run::started().press(CTRL).lose_input().snapshot([]);
    assert_eq!(run.deadline(), Some(run.now + 2000), "「Ctrl」が数え始める");
    let run = run.click(MouseButton::Left);
    assert_eq!(run.texts(), strs(&["Ctrl", "左クリック"]));
}

// OV-R-7, MOU-R-4（ADR-0006 の 5）：取りこぼしの間に離したボタンは離したとみなし、押し続けているボタンは押下中のまま
#[test]
fn ov_r_7_buttons_follow_snapshot() {
    let released = Run::started()
        .mouse_down(MouseButton::Left)
        .lose_input()
        .snapshot([]);
    assert_eq!(released.deadline(), Some(released.now + 2000));
    let held = Run::started()
        .mouse_down(MouseButton::Left)
        .lose_input()
        .snapshot_with([], [MouseButton::Left])
        .wait(10_000);
    assert_eq!(held.opacities(), [1.0]);
    let held = held.mouse_up(MouseButton::Left);
    assert_eq!(held.deadline(), Some(held.now + 2000));
}

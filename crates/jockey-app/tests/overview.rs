//! 機能横断の決めごとのうち反復 1 の範囲（overview.md の OV-R-7、構成 5.2 の取り直し待ち）。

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
    let (mut engine, _) = jockey_app::Engine::new(jockey_app::Millis::from_ms(100));
    engine.handle(
        Event::Pressed([].into_iter().collect()),
        jockey_app::Millis::from_ms(99),
    );
    engine.handle(
        Event::Key(jockey_app::KeyEvent::down(ch('A'), Some('a'))),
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
    assert_eq!(run.deadline(), None, "押下中は期限がない");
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

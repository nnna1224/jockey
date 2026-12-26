//! F3 アプリの操作のシナリオのうち、中心部分で確かめられるもの（app-control.md の S-APP-1・S-APP-3・S-APP-4）。
//! トレイ・設定ウィンドウそのものは Shell の担当。ここでは `Event::Ui` と `Engine::is_paused` を確かめる。

mod common;

use common::*;
use jockey_app::settings_doc::Settings;
use jockey_app::{Effect, Event, MouseButton, UiCommand};

// APP-R-2：起動直後は常に表示中
#[test]
fn app_r_2_starts_showing() {
    assert!(!Run::launched().is_paused());
}

// APP-R-5, APP-R-6, OV-R-2, APP-INV-3：トレイメニューから一時停止すると表示停止に入り、表示されていた内容がすぐ消える
#[test]
fn app_r_6_pause_from_tray_enters_stop() {
    let run = Run::started().tap_char(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["a"]));
    let run = run.toggle_pause();
    assert!(run.is_paused(), "「一時停止」にチェックが付く（APP-R-8）");
    assert!(run.texts().is_empty());
    assert_eq!(run.effects, [Effect::Redraw], "消えた表示を描き直す");
}

// APP-R-5, APP-R-7：一時停止中に「一時停止」を選ぶと再開し、押下の一覧を取り直してから表示する
#[test]
fn app_r_7_toggle_again_resumes() {
    let run = Run::started().toggle_pause().toggle_pause();
    assert!(!run.is_paused());
    assert_eq!(run.effects, [Effect::RequestPressedSnapshot], "OV-R-7");
    let run = run.snapshot([]).tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["b"]));
}

// APP-R-6, APP-R-7：一時停止中の入力は再開後もさかのぼって表示しない
#[test]
fn app_r_7_input_while_paused_is_never_shown() {
    let run = Run::started()
        .toggle_pause()
        .tap_char(ch('A'), 'a')
        .click(MouseButton::Left);
    assert!(run.texts().is_empty());
    let run = run.resume();
    assert!(run.texts().is_empty());
    let run = run.tap_char(ch('B'), 'b');
    assert_eq!(run.texts(), strs(&["b"]));
}

// APP-R-5, APP-R-6：設定ウィンドウから一時停止に切り替えると表示停止に入る（トレイの見た目は Shell が is_paused で合わせる）
#[test]
fn app_r_5_pause_from_settings_window() {
    let run = Run::started()
        .open_settings()
        .tap_char(ch('A'), 'a')
        .send(Event::Ui(UiCommand::SetPaused(true)));
    assert!(run.is_paused());
    assert!(run.texts().is_empty());
}

// APP-R-5, APP-INV-11：設定ウィンドウで今と同じ状態を指定しても変わらない（再開に入れ替わらない）
#[test]
fn app_r_5_setting_the_current_state_changes_nothing() {
    let run = Run::started()
        .toggle_pause()
        .open_settings()
        .send(Event::Ui(UiCommand::SetPaused(true)));
    assert!(run.is_paused());
    assert!(run.effects.is_empty(), "取り直しも描き直しも求めない");
    let run = run.tap_char(ch('A'), 'a');
    assert!(run.texts().is_empty(), "入力は表示されないまま");
    let run = run.send(Event::Ui(UiCommand::SetPaused(false)));
    assert!(!run.is_paused());
    assert_eq!(run.effects, [Effect::RequestPressedSnapshot], "OV-R-7");
}

// APP-R-8, APP-INV-6：一時停止中であることは表示領域に出さない
#[test]
fn app_inv_6_paused_state_is_not_drawn_in_overlay() {
    let run = Run::started().toggle_pause();
    assert!(run.texts().is_empty());
    assert_eq!(run.deadline(), None, "一時停止中は描き直さない（NFR-2）");
}

// APP-R-4、APP-R-9、APP-R-15：二重起動の知らせ（またはトレイの「設定」）で設定ウィンドウを開く。表示状態は変えない
#[test]
fn app_r_4_second_instance_opens_settings_window() {
    let run = Run::started().open_settings();
    assert_eq!(run.effects, [Effect::OpenSettings(Settings::default())]);
    assert!(!run.is_paused(), "表示中のまま");
    let run = run.tap_char(ch('A'), 'a');
    assert_eq!(run.texts(), strs(&["a"]));
}

// APP-R-4、APP-R-9、APP-INV-5：開いているときに開いても新しく作らず前面に出す。一時停止中のまま
#[test]
fn app_r_9_open_again_focuses_existing_window() {
    let run = Run::started()
        .toggle_pause()
        .open_settings()
        .open_settings();
    assert_eq!(run.effects, [Effect::FocusSettings]);
    assert!(run.is_paused());
}

// APP-R-10、APP-INV-7：閉じても表示状態は変わらない（一時停止中のまま）
#[test]
fn app_r_10_closing_settings_keeps_display_state() {
    let run = Run::started()
        .toggle_pause()
        .open_settings()
        .close_settings();
    assert_eq!(run.effects, [Effect::CloseSettings]);
    assert!(run.is_paused());
    let run = run.close_settings();
    assert!(run.effects.is_empty(), "開いていなければ何もしない");
}

// APP-INV-15, APP-R-2：一時停止の状態は設定ファイルに書かず、書いたファイルで起動し直しても表示中で始まる
#[test]
fn app_inv_15_paused_state_is_not_saved() {
    let mut edited = Settings::default();
    edited.appearance.anchor = jockey_app::Anchor::TopLeft;
    let paused = Run::started()
        .toggle_pause()
        .open_settings()
        .edit_settings(edited.clone());
    assert!(paused.is_paused());
    let showing = Run::started().open_settings().edit_settings(edited);
    let written = paused.written().unwrap();
    assert_eq!(
        Some(written),
        showing.written(),
        "一時停止中でも表示中でも同じ文書"
    );
    assert!(!Run::launched_with(Some(written)).is_paused());
}

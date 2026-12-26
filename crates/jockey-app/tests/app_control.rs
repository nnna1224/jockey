//! F3 アプリの操作のシナリオのうち、中心部分で確かめられるもの（app-control.md の S-APP-1・S-APP-3・S-APP-4）。
//! トレイ・設定ウィンドウそのものは Shell の担当。ここでは `Event::Ui` と `Engine::is_paused` を確かめる。

mod common;

use common::*;
use jockey_app::{Effect, MouseButton};

// APP-R-2：起動直後は常に表示中
#[test]
fn app_r_2_starts_showing() {
    assert!(!Run::launched().is_paused());
}

// APP-R-5, APP-R-6, OV-R-2：トレイメニューから一時停止すると表示停止に入り、表示されていた内容がすぐ消える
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

// APP-R-8, APP-INV-6：一時停止中であることは表示領域に出さない
#[test]
fn app_inv_6_paused_state_is_not_drawn_in_overlay() {
    let run = Run::started().toggle_pause();
    assert!(run.texts().is_empty());
    assert_eq!(run.deadline(), None, "一時停止中は描き直さない（NFR-2）");
}

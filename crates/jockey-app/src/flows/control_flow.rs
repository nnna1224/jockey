//! F3 の流れ：一時停止を切り替える（構成 5.2）。表示停止に入る・抜ける処理は `stop_flow`、設定ウィンドウの開閉は
//! `settings_flow` が持つ。

use super::State;

/// トレイメニューの「一時停止」（APP-R-5〜APP-R-7）。
pub(crate) fn toggle_pause(state: &mut State) {
    state.control.toggle_pause();
}

pub(crate) fn is_paused(state: &State) -> bool {
    state.control.is_paused()
}

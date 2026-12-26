//! F3 の流れ：一時停止を切り替える（構成 5.2）。表示停止に入る・抜ける処理は `stop_flow`、設定ウィンドウの開閉は
//! `settings_flow` が持つ。

use super::State;

/// トレイメニューの「一時停止」（APP-R-5〜APP-R-7）。
pub(crate) fn toggle_pause(state: &mut State) {
    state.control.toggle_pause();
}

/// 設定ウィンドウの一時停止のオン・オフ（APP-R-5）。
pub(crate) fn set_paused(state: &mut State, paused: bool) {
    state.control.set_paused(paused);
}

pub(crate) fn is_paused(state: &State) -> bool {
    state.control.is_paused()
}

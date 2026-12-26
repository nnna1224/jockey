//! F3・F4 の流れ：設定ウィンドウの開閉と、変えた値をすぐ効かせて保存すること（構成 5.2、appearance.md の
//! 「設定の編集」の図。Q-APR-6）。

use alloc::vec;
use alloc::vec::Vec;
use jockey_domain::control::Opening;

use super::State;
use crate::event::{Effect, Notice, SaveFailed};
use crate::settings_doc::{self, Loaded, Settings, Warning};

/// 起動時の設定：読んだ値を効かせ（APR-R-22）、壊れていたら知らせる（APR-R-23）。値の誤りは知らせない（APR-R-24）。
pub(crate) fn start(loaded: &Loaded) -> Option<Effect> {
    loaded
        .warnings
        .contains(&Warning::Broken)
        .then_some(Effect::Notify(Notice::SettingsBroken))
}

/// 開いていなければ今の設定で開き、開いていれば前面に出す（APP-R-4、APP-R-9）。表示状態は変えない（APP-INV-7）。
pub(crate) fn open(state: &mut State) -> Effect {
    match state.window.open() {
        Opening::Created => Effect::OpenSettings(state.effective.clone()),
        Opening::Focused => Effect::FocusSettings,
    }
}

/// 閉じる（「閉じる」・Esc・閉じるボタン。APP-R-10）。値は変えた時点で効いているので、捨てるものはない（APR-R-19）。
pub(crate) fn close(state: &mut State) -> Option<Effect> {
    state.window.close().then_some(Effect::CloseSettings)
}

/// 設定ウィンドウで値を変えた：すぐ効かせて描き直し、設定ファイルに書くよう求める（APR-R-19）。前と同じ値なら
/// 何もしない（ファイルも作らない。APR-R-22）。設定ウィンドウが開いていなければ受け付けない。
pub(crate) fn edit(state: &mut State, settings: Settings) -> Vec<Effect> {
    if !state.window.is_open() || settings == state.effective {
        return Vec::new();
    }
    let document = settings_doc::serialize(&settings);
    state.effective = settings;
    vec![Effect::Redraw, Effect::WriteSettings(document)]
}

/// 書けなければ知らせる。効かせた値はそのまま（APR-R-20）。
pub(crate) fn save_done(result: Result<(), SaveFailed>) -> Option<Effect> {
    result
        .err()
        .map(|SaveFailed| Effect::Notify(Notice::SaveFailed))
}

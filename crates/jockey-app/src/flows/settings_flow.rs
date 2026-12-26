//! F3・F4 の流れ：設定ウィンドウの開閉と、編集中の値（`Draft`）の保存（構成 5.2、appearance.md の「設定の編集」の図）。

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
    let effective = &state.effective;
    match state.window.open(|| effective.clone()) {
        Opening::Created(draft) => Effect::OpenSettings(draft.clone()),
        Opening::Focused => Effect::FocusSettings,
    }
}

/// 閉じる・取り消し：編集中の値を捨てる（APR-R-19、APR-INV-6）。R1 にはプレビューがないので描き直さない。
pub(crate) fn close(state: &mut State) -> Option<Effect> {
    state.window.close().then_some(Effect::CloseSettings)
}

/// 編集中の値を置き換える。保存するまで設定ファイルにも表示にも効かない（APR-R-18 の R1、APR-INV-6）。
pub(crate) fn edit(state: &mut State, settings: Settings) {
    if let Some(draft) = state.window.draft_mut() {
        *draft = settings;
    }
}

/// 編集中の値を書くよう求める。効かせるのは書けたとき（APR-R-19、APR-R-20）。
pub(crate) fn save(state: &mut State) -> Option<Effect> {
    let draft = state.window.draft()?.clone();
    let document = settings_doc::serialize(&draft);
    state.saving = Some(draft);
    Some(Effect::WriteSettings(document))
}

/// 書けたら保存した値を効かせて描き直し、ウィンドウは開いたまま（APR-R-19）。書けなければ知らせ、
/// 編集中の値も効いている値も変えない（APR-R-20）。
pub(crate) fn save_done(state: &mut State, result: Result<(), SaveFailed>) -> Vec<Effect> {
    let saved = state.saving.take();
    match (result, saved) {
        (Ok(()), Some(saved)) => {
            state.effective = saved;
            vec![Effect::Redraw]
        }
        (Ok(()), None) => Vec::new(),
        (Err(SaveFailed), _) => vec![Effect::Notify(Notice::SaveFailed)],
    }
}

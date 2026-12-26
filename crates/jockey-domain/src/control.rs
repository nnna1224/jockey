//! F3 アプリの操作（app-control.md）。反復 2 はトレイメニューからの一時停止の切り替えだけを持つ。

/// アプリ状態のうち表示状態（`表示中` ｜ `一時停止中`）。常に表示中で始まり、保存しない（APP-R-2、APP-INV-15）。
#[derive(Debug, Default)]
pub struct AppState {
    paused: bool,
}

impl AppState {
    /// トレイメニューの「一時停止」：選ぶたびに一時停止と再開が入れ替わる（APP-R-5〜APP-R-7）。
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// 一時停止中か（表示停止かを返す。APP-INV-3、APP-INV-4）。
    pub fn is_paused(&self) -> bool {
        self.paused
    }
}

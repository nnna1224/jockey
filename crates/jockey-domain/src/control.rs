//! F3 アプリの操作（app-control.md）。一時停止の切り替えと、設定ウィンドウの開閉（同時に 1 つ）。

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

    /// 設定ウィンドウの一時停止のオン・オフ：指定した状態にする。すでにその状態なら何も変わらない（APP-R-5）。
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// 一時停止中か（表示停止かを返す。APP-INV-3、APP-INV-4）。
    pub fn is_paused(&self) -> bool {
        self.paused
    }
}

/// 設定ウィンドウ状態（`なし` ｜ `表示`）。同時に最大 1 つ（APP-INV-5）。表示状態とは独立（APP-INV-7）。
/// 値は変えた時点で効かせて保存する（Q-APR-6）ので、編集中の値は持たない。
#[derive(Debug, Default)]
pub struct SettingsWindow {
    open: bool,
}

/// `SettingsWindow::open` の結果。
#[derive(Debug)]
pub enum Opening {
    /// 新しく開いた。
    Created,
    /// すでに開いていた。新しく作らずに前面に出す（APP-R-9）。
    Focused,
}

impl SettingsWindow {
    /// 設定ウィンドウを開く（トレイ・二重起動。APP-R-4、APP-R-9）。
    pub fn open(&mut self) -> Opening {
        if core::mem::replace(&mut self.open, true) {
            Opening::Focused
        } else {
            Opening::Created
        }
    }

    /// 閉じる（APP-R-10）。開いていたら `true`。
    pub fn close(&mut self) -> bool {
        core::mem::replace(&mut self.open, false)
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

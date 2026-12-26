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

/// 設定ウィンドウ状態（`なし` ｜ `表示`）。開いている間だけ編集中の値 `D`（F4 の `Draft`）を持つ
/// （APP-INV-5、APR-INV-6）。`D` は F4 が決めるので、F3 は中身を知らない。表示状態とは独立（APP-INV-7）。
#[derive(Debug)]
pub struct SettingsWindow<D> {
    draft: Option<D>,
}

impl<D> Default for SettingsWindow<D> {
    fn default() -> Self {
        Self { draft: None }
    }
}

/// `SettingsWindow::open` の結果。
#[derive(Debug)]
pub enum Opening<'a, D> {
    /// 新しく開いた。中身は編集の初めの値。
    Created(&'a D),
    /// すでに開いていた。新しく作らずに前面に出す（APP-R-9）。
    Focused,
}

impl<D> SettingsWindow<D> {
    /// 設定ウィンドウを開く（トレイ・二重起動。APP-R-4、APP-R-9）。開いていなければ `draft` の値で開く。
    pub fn open(&mut self, draft: impl FnOnce() -> D) -> Opening<'_, D> {
        if self.draft.is_some() {
            return Opening::Focused;
        }
        Opening::Created(self.draft.insert(draft()))
    }

    /// 閉じて、編集中の値を捨てる（APP-R-10、APR-INV-6）。開いていたら `true`。
    pub fn close(&mut self) -> bool {
        self.draft.take().is_some()
    }

    /// 開いているときだけ、編集中の値。
    pub fn draft(&self) -> Option<&D> {
        self.draft.as_ref()
    }

    pub fn draft_mut(&mut self) -> Option<&mut D> {
        self.draft.as_mut()
    }
}

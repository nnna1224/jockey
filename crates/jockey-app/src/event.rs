//! Shell と `Engine` の間で受け渡す値（構成 5.2）。

use alloc::string::String;
use jockey_domain::key::{KeyEvent, PressedKeys};
use jockey_domain::mouse::{DoubleClickSpec, MouseInput, PressedButtons};

use crate::settings_doc::Settings;

/// `Engine::handle` に渡す出来事。時刻は `handle` の引数で渡す（入力はそのイベント時刻、時刻を持たないものは今）。
#[derive(Debug)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseInput),
    /// `Effect::RequestPressedSnapshot` に応えて入力スレッドが作った押下の一覧。時刻は一覧を作った時刻（OV-R-7）。
    Pressed {
        keys: PressedKeys,
        buttons: PressedButtons,
    },
    /// 入力を取りこぼした：キューがあふれてイベントを捨てた、または押下の一覧を頼めなかった・積めなかった
    /// （ADR-0006 の 5）。Shell はキューを空にした後で渡す。
    InputLost,
    /// トレイ・設定ウィンドウ・二重起動の知らせからの操作。
    Ui(UiCommand),
    /// `Effect::WriteSettings` の書き込みの結果（APR-R-20）。
    SaveDone(Result<(), SaveFailed>),
    /// Windows の設定の値。起動時に最初のイベントとして渡し、設定が変わったら渡し直す（構成 8 節の 4）。
    System(SystemInfo),
    /// `Engine::next_deadline` の時刻に届く（構成 7 節）。
    Tick,
}

/// 利用者の操作（構成 5.2 の `UiCommand`）。
#[derive(Clone, Debug)]
pub enum UiCommand {
    /// トレイメニューの「一時停止」（APP-R-5）。
    TogglePause,
    /// 設定ウィンドウの一時停止のオン・オフ。すでにその状態なら何も変えない（APP-R-5）。
    SetPaused(bool),
    /// 設定ウィンドウを開く：トレイメニューの「設定」と、二重起動の知らせ（APP-R-4、APP-R-9）。
    OpenSettings,
    /// 設定ウィンドウの「閉じる」・Esc・閉じるボタン（APP-R-10）。値は変えた時点で効いているので閉じるだけ（APR-R-19）。
    CloseSettings,
    /// 設定ウィンドウで値を変えた（文字サイズは確定したとき）。すぐ効かせて保存する（APR-R-19、Q-APR-6）。
    EditSettings(Settings),
}

/// 設定ファイルに書けなかった（APR-R-20）。何で失敗したかは知らせの文に使わない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveFailed;

/// Shell が OS から読む値（構成 5.2 の `SystemInfo`）。
#[derive(Clone, Copy, Debug)]
pub struct SystemInfo {
    /// ダブルクリックの判定の値（MOU-R-16）。
    pub double_click: DoubleClickSpec,
}

/// `Engine` が Shell に求める副作用。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// 見た目が変わったので `Engine::frame` で描き直す（何も変わらないときは描かない。NFR-2）。
    Redraw,
    /// OS 上で押されているキーとボタンの一覧を `Event::Pressed` として届ける（OV-R-7、ADR-0006）。
    RequestPressedSnapshot,
    /// 設定ウィンドウを作り、この値（いま効いている設定）を欄に出す（APP-R-4、APP-R-9）。
    OpenSettings(Settings),
    /// 開いている設定ウィンドウを前面に出す（APP-R-9）。
    FocusSettings,
    /// 設定ウィンドウを閉じる（APP-R-10）。
    CloseSettings,
    /// この文書を設定ファイルに書き、結果を `Event::SaveDone` で返す（ADR-0008）。
    WriteSettings(String),
    /// 利用者に知らせる。知らせ方は Shell が決める。トースト・バルーン通知は使わない（APP-R-17、構成 9 節）。
    Notify(Notice),
}

/// 知らせる内容。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// 設定ファイルが壊れていたので、既定値で起動した（APR-R-23）。
    SettingsBroken,
    /// 設定を保存できなかった。表示には効いているが、次の起動では前の設定に戻る（APR-R-20）。
    SaveFailed,
}

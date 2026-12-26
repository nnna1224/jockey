//! Shell と `Engine` の間で受け渡す値（構成 5.2）。

use jockey_domain::key::{KeyEvent, PressedKeys};
use jockey_domain::mouse::{DoubleClickSpec, MouseInput, PressedButtons};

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
    /// トレイ・設定ウィンドウ・確認からの操作。
    Ui(UiCommand),
    /// Windows の設定の値。起動時に最初のイベントとして渡し、設定が変わったら渡し直す（構成 8 節の 4）。
    System(SystemInfo),
    /// `Engine::next_deadline` の時刻に届く（構成 7 節）。
    Tick,
}

/// 利用者の操作（構成 5.2 の `UiCommand`）。
#[derive(Clone, Copy, Debug)]
pub enum UiCommand {
    /// トレイメニューの「一時停止」（APP-R-5）。
    TogglePause,
}

/// Shell が OS から読む値（構成 5.2 の `SystemInfo`）。
#[derive(Clone, Copy, Debug)]
pub struct SystemInfo {
    /// ダブルクリックの判定の値（MOU-R-16）。
    pub double_click: DoubleClickSpec,
}

/// `Engine` が Shell に求める副作用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// 見た目が変わったので `Engine::frame` で描き直す（何も変わらないときは描かない。NFR-2）。
    Redraw,
    /// OS 上で押されているキーとボタンの一覧を `Event::Pressed` として届ける（OV-R-7、ADR-0006）。
    RequestPressedSnapshot,
}

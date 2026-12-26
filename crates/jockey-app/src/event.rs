//! Shell と `Engine` の間で受け渡す値（構成 5.2）。

use jockey_domain::key::{KeyEvent, PressedKeys};
use jockey_domain::mouse::MouseInput;

/// `Engine::handle` に渡す出来事。時刻は `handle` の引数で渡す（入力はそのイベント時刻）。
#[derive(Debug)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseInput),
    /// `Effect::RequestPressedSnapshot` に応えて入力スレッドが作った押下の一覧。時刻は一覧を作った時刻（OV-R-7）。
    Pressed(PressedKeys),
    /// `Engine::next_deadline` の時刻に届く（構成 7 節）。
    Tick,
}

/// `Engine` が Shell に求める副作用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// 見た目が変わったので `Engine::frame` で描き直す（何も変わらないときは描かない。NFR-2）。
    Redraw,
    /// OS 上で押されているキーの一覧を `Event::Pressed` として届ける（OV-R-7、ADR-0006）。
    RequestPressedSnapshot,
}

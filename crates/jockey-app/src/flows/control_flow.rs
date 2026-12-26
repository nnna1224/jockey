//! F3 の流れ：利用者の操作でアプリ状態を変える（構成 5.2）。表示停止に入る・抜ける処理は `stop_flow` が持つ。

use super::State;
use crate::event::UiCommand;

pub(crate) fn handle(state: &mut State, command: UiCommand) {
    match command {
        UiCommand::TogglePause => state.control.toggle_pause(),
    }
}

pub(crate) fn is_paused(state: &State) -> bool {
    state.control.is_paused()
}

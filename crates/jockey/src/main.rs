//! JocKey の Shell の入口。二重起動を判定して event_loop を呼び、起動できなければ知らせて終わるだけ
//! （構成 4 節・8 節の 1、APP-R-3、APP-R-4）。
#![windows_subsystem = "windows"]

mod clock;
mod event_loop;
mod exit_confirm;
mod failure;
mod input;
mod instance;
mod overlay;
mod settings_file;
mod settings_window;
mod system;
mod tray;
mod window;

use failure::{Failure, at};
use instance::Acquired;
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::{HSTRING, w};

fn main() {
    if let Err(failure) = run() {
        let text = HSTRING::from(format!("JocKey を起動できませんでした。\n{failure}"));
        // SAFETY: 所有するウィンドウなしで、生きている文字列を渡してメッセージボックスを出すだけ。
        unsafe { MessageBoxW(None, &text, w!("JocKey"), MB_OK | MB_ICONERROR) };
    }
}

/// 2 つ目なら常駐中の JocKey に知らせて、確認を出さずに終わる（APP-R-4、APP-R-16）。
fn run() -> Result<(), Failure> {
    match instance::acquire().map_err(at("二重起動を確かめる"))? {
        Acquired::AlreadyRunning => {
            instance::notify_running();
            Ok(())
        }
        // 判定のミューテックスはプロセスが終わるまで持つ（ADR-0009）
        Acquired::First(_guard) => event_loop::run(),
    }
}

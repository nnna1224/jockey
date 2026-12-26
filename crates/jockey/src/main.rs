//! JocKey の Shell の入口。event_loop を呼び、起動できなければ知らせて終わるだけ（構成 4 節、APP-R-3）。
#![windows_subsystem = "windows"]

mod clock;
mod event_loop;
mod failure;
mod input;
mod overlay;
mod system;
mod tray;
mod window;

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::{HSTRING, w};

fn main() {
    if let Err(failure) = event_loop::run() {
        let text = HSTRING::from(format!("JocKey を起動できませんでした。\n{failure}"));
        // SAFETY: 所有するウィンドウなしで、生きている文字列を渡してメッセージボックスを出すだけ。
        unsafe { MessageBoxW(None, &text, w!("JocKey"), MB_OK | MB_ICONERROR) };
    }
}

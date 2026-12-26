//! タスクトレイのアイコンと右クリックメニュー「終了」（F3 の R1 の範囲。APP-R-1）。

use std::sync::OnceLock;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DefWindowProcW, DestroyMenu, DestroyWindow, GetCursorPos,
    IDI_APPLICATION, LoadIconW, MF_STRING, PostMessageW, PostQuitMessage, RegisterWindowMessageW,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP,
    WM_CONTEXTMENU, WM_NULL, WM_RBUTTONUP, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Error, Result, w};

use crate::window;

/// アイコンの操作を受けるメッセージ。
const WM_APP_TRAY: u32 = WM_APP + 1;
const ICON_ID: u32 = 1;
const MENU_EXIT: usize = 1;

/// 表示中のトレイアイコン。落とすとアイコンを消す。
pub(crate) struct Tray {
    hwnd: HWND,
}

/// アイコンを出す。`TaskbarCreated` を受けるため、表示しないトップレベルウィンドウを持つ（構成 5.3）。
pub(crate) fn create() -> Result<Tray> {
    let hwnd = window::create(
        w!("JocKeyTray"),
        Some(procedure),
        WS_EX_TOOLWINDOW,
        WS_POPUP,
        None,
    )?;
    let tray = Tray { hwnd };
    notify(hwnd, true)?;
    Ok(tray)
}

impl Drop for Tray {
    fn drop(&mut self) {
        let _ = notify(self.hwnd, false);
        // SAFETY: 自分のウィンドウを、作ったスレッド（メインスレッド）で壊す。
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// アイコンを足す（`add`）か消す。
fn notify(hwnd: HWND, add: bool) -> Result<()> {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        ..Default::default()
    };
    if add {
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = WM_APP_TRAY;
        // SAFETY: システムの標準のアイコンを読む（共有のアイコンなので解放しない）。
        data.hIcon = unsafe { LoadIconW(None, IDI_APPLICATION)? };
        let tip: Vec<u16> = "JocKey".encode_utf16().collect();
        data.szTip[..tip.len()].copy_from_slice(&tip);
    }
    let message = if add { NIM_ADD } else { NIM_DELETE };
    // SAFETY: 埋めた構造体を渡す。
    if unsafe { Shell_NotifyIconW(message, &data) }.as_bool() {
        Ok(())
    } else {
        Err(Error::from_thread())
    }
}

/// エクスプローラーが作り直したときにブロードキャストされるメッセージ。
fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: 静的な文字列を渡してメッセージの番号を得る。
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_APP_TRAY if matches!(lparam.0 as u32 & 0xFFFF, WM_RBUTTONUP | WM_CONTEXTMENU) => {
            if show_menu(hwnd) == Some(MENU_EXIT) {
                // 確認は出さない（反復 1）。メッセージループを抜けて片付ける
                // SAFETY: このスレッドのメッセージループに終わりを知らせる。
                unsafe { PostQuitMessage(0) };
            }
            LRESULT(0)
        }
        m if m == taskbar_created() => {
            let _ = notify(hwnd, true);
            LRESULT(0)
        }
        // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

/// カーソルの位置にメニューを出し、選ばれた項目を返す。
fn show_menu(hwnd: HWND) -> Option<usize> {
    // SAFETY: メニューを作って出し、閉じたら消す。前面にしておかないと外を押しても閉じない。
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let mut cursor = POINT::default();
        let chosen = AppendMenuW(menu, MF_STRING, MENU_EXIT, w!("終了"))
            .and_then(|()| GetCursorPos(&mut cursor))
            .map(|()| {
                let _ = SetForegroundWindow(hwnd);
                let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY;
                let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
                let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                chosen.0 as usize
            });
        let _ = DestroyMenu(menu);
        chosen.ok().filter(|&id| id != 0)
    }
}

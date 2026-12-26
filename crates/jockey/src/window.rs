//! ウィンドウを作る手順の共通部分（クラスの登録と作成）。各モジュールが自分のウィンドウを作るのに使う。

use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
    WNDPROC,
};
use windows::core::{Error, PCWSTR, Result};

/// クラス `class` を（未登録なら）登録し、そのウィンドウを作る。大きさ 0 で、表示はしない。
pub(crate) fn create(
    class: PCWSTR,
    procedure: WNDPROC,
    ex_style: WINDOW_EX_STYLE,
    style: WINDOW_STYLE,
    parent: Option<HWND>,
) -> Result<HWND> {
    // SAFETY: 自分の exe のハンドルを得て、静的な文字列とウィンドウ手続きでクラスを登録し、作る。
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class_info = WNDCLASSW {
            hInstance: instance,
            lpszClassName: class,
            lpfnWndProc: procedure,
            ..Default::default()
        };
        if RegisterClassW(&class_info) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(Error::from_thread());
        }
        CreateWindowExW(
            ex_style,
            class,
            PCWSTR::null(),
            style,
            0,
            0,
            0,
            0,
            parent,
            None,
            Some(instance),
            None,
        )
    }
}

/// 何もしないウィンドウ手続き（既定の処理だけ）。
pub(crate) extern "system" fn default_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

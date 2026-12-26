//! 終了の確認「終了しますか？」（APP-R-16、APP-INV-12〜14）。
//!
//! タスクダイアログ（モーダル）で出す。所有者を持たないので他のウィンドウは無効にならず、ダイアログの
//! ループもウィンドウ宛てのメッセージを配るので、確認中も入力・表示・トレイの操作は続く（ADR-0006 の 4）。
//! 呼び出し側は `Engine` を借りていない所で呼ぶ（確認中に届くメッセージが `Engine` を使えるように）。

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, S_OK, WPARAM};
use windows::Win32::UI::Controls::{
    TASKDIALOG_BUTTON, TASKDIALOG_NOTIFICATIONS, TASKDIALOGCONFIG, TDCBF_CANCEL_BUTTON,
    TDF_ALLOW_DIALOG_CANCELLATION, TDN_CREATED, TDN_DESTROYED, TaskDialogIndirect,
};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, SetForegroundWindow};
use windows::core::{HRESULT, w};

/// 「終了」のボタンの番号（共通のボタンの番号と重ならない値）。
const EXIT_BUTTON: i32 = 100;

/// 確認の結果。
pub(crate) enum Answer {
    Exit,
    /// 「キャンセル」・閉じるボタン、すでに出ていた、または出せなかった。
    Stay,
}

/// 出ている確認（同時に最大 1 つ。APP-INV-12）。
#[derive(Clone, Copy)]
enum Shown {
    None,
    /// 出し始めてウィンドウができる前か、閉じてから答えを返す前。
    Pending,
    Open(HWND),
}

thread_local! {
    static SHOWN: Cell<Shown> = const { Cell::new(Shown::None) };
}

/// 確認を出して答えを待つ。すでに出ていれば新しく出さずに前面に出し、`Stay` を返す（APP-R-16）。
pub(crate) fn ask() -> Answer {
    match SHOWN.get() {
        Shown::Open(dialog) => {
            // SAFETY: 自分のスレッドの確認のウィンドウを前面に出すだけ。
            let _ = unsafe { SetForegroundWindow(dialog) };
            return Answer::Stay;
        }
        Shown::Pending => return Answer::Stay,
        Shown::None => {}
    }
    SHOWN.set(Shown::Pending);
    let buttons = [TASKDIALOG_BUTTON {
        nButtonID: EXIT_BUTTON,
        pszButtonText: w!("終了"),
    }];
    let config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
        dwCommonButtons: TDCBF_CANCEL_BUTTON,
        pszWindowTitle: w!("JocKey"),
        pszMainInstruction: w!("JocKey を終了しますか？"),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: IDCANCEL.0,
        pfCallback: Some(track),
        ..Default::default()
    };
    let mut chosen = 0;
    // SAFETY: 生きている設定とボタンの配列を渡し、閉じるまで待つ（その間もメッセージは配られる）。
    let shown = unsafe { TaskDialogIndirect(&config, Some(&mut chosen), None, None) };
    SHOWN.set(Shown::None);
    match shown {
        Ok(()) if chosen == EXIT_BUTTON => Answer::Exit,
        _ => Answer::Stay,
    }
}

/// 確認のウィンドウを覚えておく（もう一度終了を選ばれたときに前面に出すため）。
unsafe extern "system" fn track(
    hwnd: HWND,
    notification: u32,
    _: WPARAM,
    _: LPARAM,
    _: isize,
) -> HRESULT {
    match TASKDIALOG_NOTIFICATIONS(notification as i32) {
        TDN_CREATED => SHOWN.set(Shown::Open(hwnd)),
        TDN_DESTROYED => SHOWN.set(Shown::Pending),
        _ => {}
    }
    S_OK
}

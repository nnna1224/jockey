//! 二重起動の判定と、常駐中の JocKey への知らせ（ADR-0009、APP-R-4、APP-R-17、APP-INV-1）。

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, ChangeWindowMessageFilterEx, FindWindowExW, GetWindowThreadProcessId,
    HWND_MESSAGE, MSGFLT_ALLOW, PostMessageW, WM_APP,
};
use windows::core::{PCWSTR, Result, w};

/// セッションごとの名前空間のミューテックス。GUID は JocKey に固有の固定値（ADR-0009）。
const MUTEX_NAME: PCWSTR = w!("Local\\JocKey-{5ed0ae8a-8186-4c6c-adf8-201e25ef8b48}");
/// 常駐中の JocKey のメインのメッセージ専用ウィンドウのクラス名。2 つ目はこれで探す。
pub(crate) const MAIN_CLASS: PCWSTR = w!("JocKeyMain-5ed0ae8a-8186-4c6c-adf8-201e25ef8b48");
/// 2 つ目から 1 つ目への「もう一度起動された」（`WM_APP` の範囲の固定値。ADR-0009）。
pub(crate) const WM_APP_SECOND_INSTANCE: u32 = WM_APP + 2;
/// 1 つ目が起動の途中でウィンドウがまだないときの探し直し（50 ms おきに 1 秒まで。ADR-0009）。
const RETRY_INTERVAL: Duration = Duration::from_millis(50);
const RETRY_COUNT: u32 = 20;

/// 起動の判定の結果。
pub(crate) enum Acquired {
    First(InstanceGuard),
    AlreadyRunning,
}

/// 1 つ目が持つミューテックス。明示して解放せず、プロセスが終われば OS が閉じる（ADR-0009）。
pub(crate) struct InstanceGuard {
    _mutex: HANDLE,
}

/// ミューテックスを作り、すでにあれば二重起動とみなす。権限が足りず開けないとき（管理者の 1 つ目）も同じ。
pub(crate) fn acquire() -> Result<Acquired> {
    // SAFETY: 既定のセキュリティで、静的な名前のミューテックスを作る。直後に同じスレッドの最後のエラーを読む。
    let (created, error) = unsafe {
        let created = CreateMutexW(None, false, MUTEX_NAME);
        (created, GetLastError())
    };
    match created {
        Ok(_) if error == ERROR_ALREADY_EXISTS => Ok(Acquired::AlreadyRunning),
        Ok(mutex) => Ok(Acquired::First(InstanceGuard { _mutex: mutex })),
        Err(_) if error == ERROR_ACCESS_DENIED => Ok(Acquired::AlreadyRunning),
        Err(failure) => Err(failure),
    }
}

/// 1 つ目のメインのウィンドウを（起動の途中なら探し直して）見つけ、前面に出る権利を渡せれば渡してから知らせる。
/// 見つからなければ何もしない（ADR-0009）。
pub(crate) fn notify_running() {
    let Some(main) = (0..RETRY_COUNT).find_map(|attempt| {
        if attempt > 0 {
            sleep(RETRY_INTERVAL);
        }
        // SAFETY: 静的なクラス名でメッセージ専用ウィンドウを探すだけ。
        unsafe { FindWindowExW(Some(HWND_MESSAGE), None, MAIN_CLASS, PCWSTR::null()) }.ok()
    }) else {
        return;
    };
    let mut process = 0;
    // SAFETY: 見つけたウィンドウのプロセスを読み、その相手に前面に出る権利を渡し、値だけのメッセージをポストする。
    // 権利を渡せない（自分が前面にない）ときもポストはする（相手は前面に出られないことがあるだけ）。
    // 相手が終わっていてポストできないときは、知らせないまま終わる。
    unsafe {
        GetWindowThreadProcessId(main, Some(&mut process));
        let _ = AllowSetForegroundWindow(process);
        let _ = PostMessageW(Some(main), WM_APP_SECOND_INSTANCE, WPARAM(0), LPARAM(0));
    }
}

/// 管理者として動いていても、普通の権限の 2 つ目からの知らせだけは `main` に通す（UIPI。ADR-0009）。
pub(crate) fn listen(main: HWND) -> Result<()> {
    // SAFETY: 自分のウィンドウの、1 つのメッセージの受け入れの設定を変える。
    unsafe { ChangeWindowMessageFilterEx(main, WM_APP_SECOND_INSTANCE, MSGFLT_ALLOW, None) }
}

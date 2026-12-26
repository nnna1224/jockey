//! 接続中のモニタの作業領域と DPI（ADR-0007）、ダブルクリックの判定値（MOU-R-16）。座標は物理ピクセル（PerMonitorV2）。

use core::num::NonZeroU32;

use jockey_app::{DoubleClickSpec, Monitor, MonitorId, MonitorLayout, Rect, Span};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MONITORINFOEXW,
    MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXDOUBLECLK, SM_CYDOUBLECLK};
use windows::core::{Error, Result};

/// 接続中のモニタ。R1 の暫定では主モニタだけを読む（表示先のモニタを選ぶ設定ウィンドウを作るときに全モニタにする。構成 14 節）。
pub(crate) fn snapshot() -> Result<MonitorLayout> {
    // SAFETY: 引数だけで主モニタのハンドルを得る。
    let primary = unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) };
    Ok(MonitorLayout::new(monitor(primary)?, Vec::new()))
}

/// モニタの識別子（デバイス名 `\\.\DISPLAYn`）・作業領域（タスクバーを除く）・DPI。
fn monitor(handle: HMONITOR) -> Result<Monitor> {
    let mut info = MONITORINFOEXW {
        monitorInfo: MONITORINFO {
            cbSize: size_of::<MONITORINFOEXW>() as u32,
            ..Default::default()
        },
        ..Default::default()
    };
    let (mut dpi_x, mut dpi_y) = (0, 0);
    // SAFETY: 大きさを入れた書き込み先を渡して、モニタの情報と DPI を読む。
    unsafe {
        GetMonitorInfoW(handle, (&raw mut info).cast()).ok()?;
        GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y)?;
    }
    let name = &info.szDevice;
    let length = name
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(name.len());
    let RECT {
        left,
        top,
        right,
        bottom,
    } = info.monitorInfo.rcWork;
    let invalid = || Error::from_hresult(windows::Win32::Foundation::E_UNEXPECTED);
    Ok(Monitor {
        id: MonitorId::new(&String::from_utf16_lossy(&name[..length])).ok_or_else(invalid)?,
        work_area: Rect::from_edges(left, top, right, bottom),
        dpi: NonZeroU32::new(dpi_x).ok_or_else(invalid)?,
    })
}

/// ダブルクリックの判定の値（MOU-R-16）：時間と、2 回目を押してよい矩形の幅・高さ。
pub(crate) fn double_click() -> DoubleClickSpec {
    // SAFETY: 引数のないシステム設定の読み取り。
    let (interval, width, height) = unsafe {
        (
            GetDoubleClickTime(),
            GetSystemMetrics(SM_CXDOUBLECLK),
            GetSystemMetrics(SM_CYDOUBLECLK),
        )
    };
    let size = |metric: i32| metric.unsigned_abs();
    DoubleClickSpec::new(
        Span::from_ms(u64::from(interval)),
        size(width),
        size(height),
    )
}

//! 接続中のモニタの作業領域と DPI（ADR-0007）、ダブルクリックの判定値（MOU-R-16）。座標は物理ピクセル（PerMonitorV2）。

use core::num::NonZeroU32;

use jockey_app::{DoubleClickSpec, Monitor, MonitorId, MonitorLayout, Rect, Span};
use windows::Win32::Foundation::{E_UNEXPECTED, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MONITORINFOF_PRIMARY, SM_CXDOUBLECLK, SM_CYDOUBLECLK,
};
use windows::core::{BOOL, Error, Result};

/// 接続中のすべてのモニタ（APR-R-6、APR-R-7）。表示の変化の知らせ（`WM_DISPLAYCHANGE`・`WM_DPICHANGED`・
/// `WM_SETTINGCHANGE`）で読み直す（構成 5.3）。
pub(crate) fn snapshot() -> Result<MonitorLayout> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: 列挙の間だけ生きている Vec を渡し、コールバックがそこにハンドルを足す。
    unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM((&raw mut handles) as isize),
        )
        .ok()?;
    }
    let (primary, others): (Vec<_>, Vec<_>) = handles
        .into_iter()
        .map(monitor)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .partition(|(_, is_primary)| *is_primary);
    let primary = primary.into_iter().next().ok_or_else(unexpected)?.0;
    Ok(MonitorLayout::new(
        primary,
        others.into_iter().map(|(monitor, _)| monitor).collect(),
    ))
}

unsafe extern "system" fn collect(handle: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `snapshot` が渡した、列挙の間だけ生きている Vec。
    unsafe { (*(data.0 as *mut Vec<HMONITOR>)).push(handle) };
    BOOL::from(true)
}

/// モニタの識別子（デバイス名 `\\.\DISPLAYn`）・作業領域（タスクバーを除く）・DPI と、主モニタか。
fn monitor(handle: HMONITOR) -> Result<(Monitor, bool)> {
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
    let monitor = Monitor {
        id: MonitorId::new(&String::from_utf16_lossy(&name[..length])).ok_or_else(unexpected)?,
        work_area: Rect::from_edges(left, top, right, bottom),
        dpi: NonZeroU32::new(dpi_x).ok_or_else(unexpected)?,
    };
    Ok((
        monitor,
        info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
    ))
}

fn unexpected() -> Error {
    Error::from_hresult(E_UNEXPECTED)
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

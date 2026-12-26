//! 表示先のモニタ（主モニタ）の作業領域と DPI（ADR-0007）、ダブルクリックの判定値（MOU-R-16）。座標は物理ピクセル（PerMonitorV2）。

use jockey_app::{DoubleClickSpec, Span};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXDOUBLECLK, SM_CYDOUBLECLK, SPI_GETWORKAREA,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::Result;

/// 既定の DPI（倍率 1.0）。
const BASE_DPI: f32 = 96.0;

#[derive(Clone, Copy)]
pub(crate) struct SystemInfo {
    /// 主モニタの作業領域（タスクバーを除く）。
    pub(crate) work_area: RECT,
    /// DPI ÷ 96。
    pub(crate) scale: f32,
}

pub(crate) fn snapshot() -> Result<SystemInfo> {
    let mut work_area = RECT::default();
    let (mut dpi_x, mut dpi_y) = (0, 0);
    // SAFETY: 書き込み先の構造体と数を渡して、主モニタの作業領域と DPI を読む。
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut work_area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )?;
        let primary = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        GetDpiForMonitor(primary, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y)?;
    }
    Ok(SystemInfo {
        work_area,
        scale: dpi_x as f32 / BASE_DPI,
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

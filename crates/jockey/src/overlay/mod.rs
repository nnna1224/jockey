//! オーバーレイ：クリックを通すレイヤードウィンドウ 1 枚に、Direct2D/DirectWrite で項目を描く（ADR-0005）。

use jockey_app::{Frame, MonitorLayout, Placed, Rect, Size};
use windows::Win32::Foundation::{COLORREF, D2DERR_RECREATE_TARGET, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL, DWRITE_TEXT_METRICS,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
    HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow, ULW_ALPHA, UpdateLayeredWindow,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Error, PCWSTR, Result, w};

use crate::window;
/// 背景の不透明度（appearance.md の既定値 70%。R1 の固定値）。大きさと位置は `jockey_app::Screen` が決める。
const BACKGROUND_ALPHA: f32 = 0.7;
/// 文字のフォント（appearance.md の既定値 Yu Gothic UI、太さは SemiBold。R1 の固定値）。
const FONT: PCWSTR = w!("Yu Gothic UI");

pub(crate) struct Overlay {
    hwnd: HWND,
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    /// 文字の大きさごとに作り直す文字の書式。
    format: Option<(f32, IDWriteTextFormat)>,
}

pub(crate) fn create() -> Result<Overlay> {
    let hwnd = window::create(
        w!("JocKeyOverlay"),
        Some(window::default_procedure),
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        WS_POPUP,
        None,
    )?;
    // SAFETY: 引数だけでファクトリを作る。
    let factories = unsafe {
        D2D1CreateFactory::<ID2D1Factory>(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).and_then(|d2d| {
            Ok((
                d2d,
                DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED)?,
            ))
        })
    };
    let destroy = |error| {
        // SAFETY: 作ったばかりの自分のウィンドウを壊す。
        let _ = unsafe { DestroyWindow(hwnd) };
        error
    };
    let (d2d, dwrite) = factories.map_err(destroy)?;
    let target = create_target(&d2d).map_err(destroy)?;
    Ok(Overlay {
        hwnd,
        d2d,
        dwrite,
        target,
        format: None,
    })
}

/// ソフトウェア・乗算済みアルファの DC レンダーターゲット。1 単位 = 1 物理ピクセル（DPI 96 とする）。
fn create_target(d2d: &ID2D1Factory) -> Result<ID2D1DCRenderTarget> {
    let properties = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    // SAFETY: 値だけの構造体を渡す。
    let target = unsafe { d2d.CreateDCRenderTarget(&properties)? };
    // SAFETY: 作ったターゲットの設定。透過する背景には ClearType を使えないのでグレースケールにする。
    unsafe { target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE) };
    Ok(target)
}

impl Overlay {
    /// 項目を表示先のモニタに、`Screen::place` の位置で描いて出す。項目が無ければ隠す（ADR-0005 の 4・6）。
    pub(crate) fn draw(&mut self, frame: &Frame, monitors: &MonitorLayout) -> Result<()> {
        if frame.items.is_empty() {
            self.hide();
            return Ok(());
        }
        let screen = frame.screen(monitors);
        let format = self.format(screen.font_size())?;
        let texts: Vec<Vec<u16>> = frame
            .items
            .iter()
            .map(|item| item.text.encode_utf16().collect())
            .collect();
        let sizes = texts
            .iter()
            .map(|text| self.measure(text, &format))
            .collect::<Result<Vec<_>>>()?;
        let placed = screen.place(&sizes);
        let surface = Surface::new(placed.window.size)?;
        self.render(
            &surface,
            &placed,
            &texts,
            frame,
            &format,
            screen.corner_radius(),
        )?;
        self.show(&surface, &placed)
    }

    pub(crate) fn hide(&mut self) {
        // SAFETY: 自分のウィンドウを隠す（戻り値は前の表示状態で、失敗ではない）。
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }

    /// 文字の大きさ（物理ピクセル）ごとに作り直す書式。
    fn format(&mut self, font_size: f32) -> Result<IDWriteTextFormat> {
        if let Some((cached, format)) = &self.format
            && *cached == font_size
        {
            return Ok(format.clone());
        }
        // SAFETY: 静的な文字列と値を渡して書式を作り、折り返さない設定にする。
        let format = unsafe {
            let format = self.dwrite.CreateTextFormat(
                FONT,
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                font_size,
                w!("ja-JP"),
            )?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            format
        };
        self.format = Some((font_size, format.clone()));
        Ok(format)
    }

    /// 文字の大きさ（物理ピクセルに切り上げる。余白は `Screen::place` が足す）。
    fn measure(&self, text: &[u16], format: &IDWriteTextFormat) -> Result<Size> {
        let mut metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY: 文字列と書式からレイアウトを作り、その寸法を書き込み先に読む。
        unsafe {
            self.dwrite
                .CreateTextLayout(text, format, f32::MAX, f32::MAX)?
                .GetMetrics(&mut metrics)?;
        }
        Ok(Size {
            width: metrics.widthIncludingTrailingWhitespace.ceil() as u32,
            height: metrics.height.ceil() as u32,
        })
    }

    fn render(
        &mut self,
        surface: &Surface,
        placed: &Placed,
        texts: &[Vec<u16>],
        frame: &Frame,
        format: &IDWriteTextFormat,
        radius: u32,
    ) -> Result<()> {
        let bounds = RECT {
            left: 0,
            top: 0,
            right: placed.window.size.width as i32,
            bottom: placed.window.size.height as i32,
        };
        let radius = radius as f32;
        let target = &self.target;
        // SAFETY: 生きている DC にターゲットを結び付け、BeginDraw〜EndDraw の間だけ描く。
        let drawn = unsafe {
            target.BindDC(surface.dc, &bounds)?;
            let background = target.CreateSolidColorBrush(&gray(0.0), None)?;
            let foreground = target.CreateSolidColorBrush(&gray(1.0), None)?;
            target.BeginDraw();
            target.Clear(Some(&D2D1_COLOR_F::default())); // 透明
            for placed_item in &placed.items {
                let item = &frame.items[placed_item.index];
                background.SetOpacity(BACKGROUND_ALPHA * item.opacity);
                foreground.SetOpacity(item.opacity);
                let rounded = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(placed_item.area),
                    radiusX: radius,
                    radiusY: radius,
                };
                target.FillRoundedRectangle(&rounded, &background);
                target.DrawText(
                    &texts[placed_item.index],
                    format,
                    &d2d_rect(placed_item.text),
                    &foreground,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            target.EndDraw(None, None)
        };
        if let Err(error) = &drawn
            && error.code() == D2DERR_RECREATE_TARGET
        {
            self.target = create_target(&self.d2d)?;
        }
        drawn
    }

    fn show(&self, surface: &Surface, placed: &Placed) -> Result<()> {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let window = placed.window;
        // SAFETY: 描き終えた DC の内容を、位置・大きさと一緒に自分のウィンドウへ渡し、奪わずに出す。
        unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&POINT {
                    x: window.x,
                    y: window.y,
                }),
                Some(&SIZE {
                    cx: window.size.width as i32,
                    cy: window.size.height as i32,
                }),
                Some(surface.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )?;
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
        Ok(())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        // SAFETY: 自分のウィンドウを、作ったスレッド（メインスレッド）で壊す。
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// 不透明な灰色（1.0 が白、0.0 が黒）。項目の不透明度はブラシで掛ける。
fn gray(level: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: level,
        g: level,
        b: level,
        a: 1.0,
    }
}

fn d2d_rect(rect: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.x as f32,
        top: rect.y as f32,
        right: rect.right() as f32,
        bottom: rect.bottom() as f32,
    }
}

/// 描画先：メモリ DC に選んだ 32bpp・上から下の DIB セクション。落とすと片付ける。
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
}

impl Surface {
    fn new(size: Size) -> Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.width as i32,
                biHeight: -(size.height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: 画面と互換のメモリ DC を作り、DIB を作って選ぶ。失敗したら作ったものを消す。
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(Error::from_thread());
            }
            let mut bits = core::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
                .inspect_err(|_| {
                    let _ = DeleteDC(dc);
                })?;
            let previous = SelectObject(dc, bitmap.into());
            Ok(Self {
                dc,
                bitmap,
                previous,
            })
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: 自分で作った DC と DIB を、選ぶ前の状態に戻してから消す。
        unsafe {
            SelectObject(self.dc, self.previous);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

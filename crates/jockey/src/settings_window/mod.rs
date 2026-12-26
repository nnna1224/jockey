//! 設定ウィンドウ（F3 の枠：APP-R-5、APP-R-9〜APP-R-11、APP-R-15。F4 の R1 の項目は `appearance_section`）。
//!
//! 普通のトップレベルウィンドウに Common Controls 6 のコントロールを置き、PerMonitorV2 で DPI に合わせて大きさと
//! 文字を変える（ADR-0007）。開閉の状態と編集中の値は `Engine` が持ち（`Effect::OpenSettings`・`FocusSettings`・
//! `CloseSettings`）、このモジュールは画面だけを持つ。利用者の操作は `Notice` にしてメインのウィンドウへポストし、
//! 何をするかは `event_loop` が決める（`tray` と同じ形。ウィンドウ手続きは `Engine` を借りない）。
//! キーボードだけで操作できるよう、メッセージループが `dialog_message` を通す（Tab・矢印・Enter で保存・Esc で閉じる）。

mod appearance_section;
mod notice;

use std::cell::Cell;

use jockey_app::settings_doc::Settings;
use jockey_app::{MonitorLayout, Notice as AppNotice};
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, CreateFontIndirectW, GetMonitorInfoW, HBRUSH, HFONT, MONITOR_DEFAULTTONEAREST,
    MONITORINFO, MonitorFromPoint,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    BST_CHECKED, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS, INITCOMMONCONTROLSEX,
    InitCommonControlsEx, WC_BUTTON, WC_STATIC,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI,
    SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BN_CLICKED, BS_AUTOCHECKBOX, BS_DEFPUSHBUTTON, BS_PUSHBUTTON,
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetDlgItem, GetNextDlgTabItem,
    GetWindowTextLengthW, GetWindowTextW, HMENU, IDC_ARROW, IDCANCEL, IDOK, IsChild,
    IsDialogMessageW, IsIconic, LoadCursorW, LoadIconW, MSG, NONCLIENTMETRICSW, PostMessageW,
    RegisterClassExW, SPI_GETNONCLIENTMETRICS, SW_RESTORE, SW_SHOWNORMAL, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetForegroundWindow, SetWindowPos, SetWindowTextW, ShowWindow,
    WA_INACTIVE, WINDOW_EX_STYLE, WINDOW_STYLE, WM_ACTIVATE, WM_CLOSE, WM_COMMAND, WM_DPICHANGED,
    WM_SETFONT, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_GROUP, WS_MINIMIZEBOX, WS_OVERLAPPED,
    WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};
use windows::core::{Error, HSTRING, Owned, PCWSTR, Result, w};

use appearance_section::AppearanceSection;
pub(crate) use notice::{notice_from_wparam, notice_to_wparam, show_box};

const CLASS: PCWSTR = w!("JocKeySettings");
/// クライアント領域の大きさと余白（DIP。96 DPI での値）。
const WIDTH: i32 = 400;
const MARGIN: i32 = 12;
const BUTTON: (i32, i32) = (75, 23);
/// 枠の部分の上端（F4 の節の下）。
const FRAME_TOP: i32 = MARGIN + appearance_section::HEIGHT + 10;
const HEIGHT: i32 = FRAME_TOP + 68 + BUTTON.1 + MARGIN;

const PAUSE: i32 = 200;
const EXIT: i32 = 201;
const STATUS: i32 = 202;
/// 「保存」は `IDOK`（Enter）、「取り消し」は `IDCANCEL`（Esc）にして、`IsDialogMessageW` の既定の動きに乗る。
const SAVE: i32 = IDOK.0;
const CANCEL: i32 = IDCANCEL.0;

/// 子のコントロール 1 つ。位置と大きさは DIP で、ウィンドウの DPI に合わせて拡大する。作る順が Tab の順になる。
#[derive(Clone, Copy)]
struct Control {
    id: i32,
    class: PCWSTR,
    text: PCWSTR,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    rect: (i32, i32, i32, i32),
}

impl Control {
    const fn new(
        id: i32,
        class: PCWSTR,
        text: PCWSTR,
        style: i32,
        rect: (i32, i32, i32, i32),
    ) -> Self {
        Self {
            id,
            class,
            text,
            style: WINDOW_STYLE(style as u32),
            ex_style: WINDOW_EX_STYLE(0),
            rect,
        }
    }

    const fn below(self, top: i32) -> Self {
        let (x, y, width, height) = self.rect;
        Self {
            rect: (x, y + top, width, height),
            ..self
        }
    }
}

const TAB_GROUP: i32 = (WS_TABSTOP.0 | WS_GROUP.0) as i32;

/// 枠のコントロール（`FRAME_TOP` からの位置）：一時停止（APP-R-5）、知らせの欄、終了（APP-R-11）・保存・取り消し（APR-R-19）。
const FRAME: [Control; 5] = [
    Control::new(
        PAUSE,
        WC_BUTTON,
        w!("一時停止(&P)"),
        BS_AUTOCHECKBOX | TAB_GROUP,
        (MARGIN, 0, 200, 20),
    ),
    Control::new(
        STATUS,
        WC_STATIC,
        w!(""),
        WS_GROUP.0 as i32,
        (MARGIN, 28, WIDTH - 2 * MARGIN, 32),
    ),
    Control::new(
        EXIT,
        WC_BUTTON,
        w!("終了(&X)"),
        BS_PUSHBUTTON | TAB_GROUP,
        (MARGIN, 68, BUTTON.0, BUTTON.1),
    ),
    Control::new(
        SAVE,
        WC_BUTTON,
        w!("保存"),
        BS_DEFPUSHBUTTON | TAB_GROUP,
        (WIDTH - MARGIN - 2 * BUTTON.0 - 8, 68, BUTTON.0, BUTTON.1),
    ),
    Control::new(
        CANCEL,
        WC_BUTTON,
        w!("取り消し"),
        BS_PUSHBUTTON | TAB_GROUP,
        (WIDTH - MARGIN - BUTTON.0, 68, BUTTON.0, BUTTON.1),
    ),
];

fn controls() -> impl Iterator<Item = Control> {
    let appearance = appearance_section::CONTROLS
        .into_iter()
        .map(|control| control.below(MARGIN));
    appearance.chain(FRAME.into_iter().map(|control| control.below(FRAME_TOP)))
}

/// 設定ウィンドウからメインのウィンドウへ渡す操作。`WPARAM` に入れて運ぶ。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    /// F4 の項目の値を変えた（`UiCommand::EditSettings`）。
    Edited = 1,
    /// 文字サイズの欄からフォーカスが離れた。欄を有効な値に直す（APR-R-1、APR-R-2）。
    Commit,
    /// 一時停止のオン・オフを変えた（APP-R-5）。
    PauseChanged,
    /// 「保存」・Enter（APR-R-19）。
    Save,
    /// 「取り消し」・Esc・閉じるボタン（APR-R-19、APP-R-10）。
    Close,
    /// 「終了」（APP-R-11。確認は `exit_confirm`）。
    Exit,
    /// ウィンドウの DPI が変わった（大きさは変えた。文字と配置を合わせ、モニタの一覧も読み直す）。
    DpiChanged,
}

impl Notice {
    const ALL: [Self; 7] = [
        Self::Edited,
        Self::Commit,
        Self::PauseChanged,
        Self::Save,
        Self::Close,
        Self::Exit,
        Self::DpiChanged,
    ];

    pub(crate) fn from_wparam(wparam: WPARAM) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|notice| *notice as usize == wparam.0)
    }
}

/// 知らせの欄に出すもの。
pub(crate) enum Status {
    Saved,
    Notice(AppNotice),
}

/// ウィンドウ手続きが使う、メインのウィンドウへの道。メインスレッドでだけ使う。
#[derive(Clone, Copy)]
struct Link {
    main: HWND,
    message: u32,
}

thread_local! {
    static LINK: Cell<Option<Link>> = const { Cell::new(None) };
    /// 開いている設定ウィンドウ（`dialog_message` が使う。同時に最大 1 つ。APP-INV-5）。
    static OPEN: Cell<Option<HWND>> = const { Cell::new(None) };
    /// 前面でなくなったときにフォーカスを持っていたコントロール（前面に戻ったときに戻す）。
    static FOCUS: Cell<Option<HWND>> = const { Cell::new(None) };
}

/// 開いている設定ウィンドウ。落とすとウィンドウを壊す。
pub(crate) struct SettingsWindow {
    hwnd: HWND,
    appearance: AppearanceSection,
    /// 最後に `Engine` へ渡した値（`take_edit` が変わったときだけ渡すため）。
    edited: Settings,
    /// 子のコントロールの文字。ウィンドウを壊した後に壊れる（フィールドは `drop` の後に落ちる）。
    font: Owned<HFONT>,
}

/// 設定ウィンドウを、カーソルのあるモニタの中央に作って前面に出す。操作は `main` に `message`（`WPARAM` が
/// `Notice`）で渡す。`settings` は編集の初めの値、`paused` は今の一時停止（APP-INV-4）。
pub(crate) fn open(
    main: HWND,
    message: u32,
    settings: &Settings,
    monitors: &MonitorLayout,
    paused: bool,
) -> Result<SettingsWindow> {
    LINK.set(Some(Link { main, message }));
    let hwnd = create_window()?;
    let built = build(hwnd, settings, monitors, paused);
    if built.is_err() {
        // SAFETY: 作ったばかりの自分のウィンドウを壊す。
        let _ = unsafe { DestroyWindow(hwnd) };
    }
    let window = built?;
    OPEN.set(Some(hwnd));
    FOCUS.set(None);
    // SAFETY: 自分のウィンドウを出して前面に出す（トレイのメニュー、または 2 つ目から権利を受けている。ADR-0009）。
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(hwnd);
    }
    Ok(window)
}

/// 子のコントロールを作り、文字と配置を合わせ、値を入れる。
fn build(
    hwnd: HWND,
    settings: &Settings,
    monitors: &MonitorLayout,
    paused: bool,
) -> Result<SettingsWindow> {
    // SAFETY: 自分の exe のハンドルを得て、自分のウィンドウの子を、静的な文字列で作る。
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        for control in controls() {
            CreateWindowExW(
                control.ex_style,
                control.class,
                control.text,
                control.style | WS_CHILD | WS_VISIBLE,
                0,
                0,
                0,
                0,
                Some(hwnd),
                Some(HMENU(control.id as _)),
                Some(instance),
                None,
            )?;
        }
    }
    let font = apply_font(hwnd)?;
    layout(hwnd);
    let window = SettingsWindow {
        hwnd,
        appearance: AppearanceSection::fill(hwnd, &settings.appearance, monitors),
        edited: settings.clone(),
        font,
    };
    window.set_paused(paused);
    Ok(window)
}

/// クラスを（未登録なら）登録し、カーソルのあるモニタの中央に、そのモニタの DPI での大きさで作る（表示はしない）。
fn create_window() -> Result<HWND> {
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    // SAFETY: 初期化の構造体、クラスの情報、書き込み先を渡し、自分の exe のハンドルでクラスを登録して作る。
    unsafe {
        let controls = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_UPDOWN_CLASS,
        };
        let _ = InitCommonControlsEx(&controls);
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            // exe のアイコン（リソース ID 1）。共有のアイコンなので壊さない
            hIcon: LoadIconW(Some(instance), PCWSTR(1 as _))?,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as _),
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(Error::from_thread());
        }
        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(monitor, &mut info).ok()?;
        let (mut dpi, mut _dpi_y) = (0, 0);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut _dpi_y)?;
        let mut frame = RECT {
            right: scale(WIDTH, dpi),
            bottom: scale(HEIGHT, dpi),
            ..Default::default()
        };
        AdjustWindowRectExForDpi(&mut frame, style, false, WINDOW_EX_STYLE(0), dpi)?;
        let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
        let work = info.rcWork;
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            w!("JocKey の設定"),
            style,
            work.left + (work.right - work.left - width) / 2,
            work.top + (work.bottom - work.top - height) / 2,
            width,
            height,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

/// DIP を `dpi` での物理ピクセルにする（四捨五入）。
fn scale(dip: i32, dpi: u32) -> i32 {
    ((i64::from(dip) * i64::from(dpi) + 48) / 96) as i32
}

/// ウィンドウの DPI での Windows のメッセージの文字（ダイアログと同じ文字）を作り、すべての子に付ける。
fn apply_font(hwnd: HWND) -> Result<Owned<HFONT>> {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SAFETY: 大きさを入れた書き込み先に、ウィンドウの DPI での値を読み、文字を作って子に付ける。
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            metrics.cbSize,
            Some((&raw mut metrics).cast()),
            0,
            dpi,
        )?;
        let font = Owned::new(CreateFontIndirectW(&metrics.lfMessageFont));
        if font.is_invalid() {
            return Err(Error::from_thread());
        }
        for control in controls() {
            send(
                hwnd,
                control.id,
                WM_SETFONT,
                WPARAM(font.0 as usize),
                LPARAM(1),
            );
        }
        Ok(font)
    }
}

/// 子をウィンドウの DPI での位置と大きさに置く。
fn layout(hwnd: HWND) {
    // SAFETY: 自分のウィンドウの DPI を読み、自分の子を動かす。
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        for control in controls() {
            let (x, y, width, height) = control.rect;
            if let Ok(child) = GetDlgItem(Some(hwnd), control.id) {
                let [x, y, width, height] = [x, y, width, height].map(|dip| scale(dip, dpi));
                let _ = SetWindowPos(
                    child,
                    None,
                    x,
                    y,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }
    appearance_section::after_layout(hwnd);
}

impl SettingsWindow {
    /// 前面に出す（APP-R-9）。最小化されていれば元に戻す。
    pub(crate) fn focus(&self) {
        // SAFETY: 自分のウィンドウを元に戻して前面に出すだけ。
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    /// 欄の値が最後に渡した値から変わっていれば、その値（`UiCommand::EditSettings`）。変わったら知らせの欄を消す
    /// （「保存しました」が変更の後に残らないように）。欄を書き直しただけの通知では何も返さない。
    pub(crate) fn take_edit(&mut self) -> Option<Settings> {
        let settings = Settings {
            appearance: self.appearance.read(self.hwnd),
        };
        if settings == self.edited {
            return None;
        }
        set_text(self.hwnd, STATUS, "");
        self.edited = settings.clone();
        Some(settings)
    }

    /// 文字サイズの欄を有効な値に直す（APR-R-1、APR-R-2）。
    pub(crate) fn commit(&mut self) {
        self.appearance.commit(self.hwnd);
    }

    /// 一時停止のチェック。
    pub(crate) fn paused(&self) -> bool {
        send(self.hwnd, PAUSE, BM_GETCHECK, WPARAM(0), LPARAM(0)) == BST_CHECKED.0 as isize
    }

    /// 一時停止のチェックを今の状態に合わせる（APP-R-8、APP-INV-4）。
    pub(crate) fn set_paused(&self, paused: bool) {
        send(
            self.hwnd,
            PAUSE,
            BM_SETCHECK,
            WPARAM(usize::from(paused)),
            LPARAM(0),
        );
    }

    /// モニタの一覧が変わった：表示先の選択肢を作り直す（選んでいた値は保つ。APR-R-6）。
    pub(crate) fn set_monitors(&mut self, monitors: &MonitorLayout) {
        self.appearance.set_monitors(self.hwnd, monitors);
    }

    /// DPI が変わった：文字と配置を新しい DPI に合わせる（ADR-0007）。
    pub(crate) fn fit_dpi(&mut self) {
        if let Ok(font) = apply_font(self.hwnd) {
            self.font = font;
        }
        layout(self.hwnd);
    }

    /// 知らせの欄に出す（保存の失敗 APR-R-20 など。トースト・バルーンは使わない。APP-R-17）。
    pub(crate) fn show_status(&self, status: Status) {
        let text = match status {
            Status::Saved => "保存しました。",
            Status::Notice(notice) => notice::text(notice),
        };
        set_text(self.hwnd, STATUS, text);
    }
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        OPEN.set(None);
        // SAFETY: 自分のウィンドウを、作ったスレッド（メインスレッド）で壊す。
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

/// 開いている設定ウィンドウ宛てのキーボードの操作（Tab・矢印・Enter・Esc・Alt+文字）なら処理して `true`。
/// メッセージループが `TranslateMessage`・`DispatchMessageW` の前に呼ぶ。
pub(crate) fn dialog_message(message: &MSG) -> bool {
    // SAFETY: 開いている自分のウィンドウと、受けたメッセージを渡す。
    OPEN.get()
        .is_some_and(|hwnd| unsafe { IsDialogMessageW(hwnd, message) }.as_bool())
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND => {
            let (id, code) = ((wparam.0 & 0xFFFF) as i32, (wparam.0 >> 16) as u32 & 0xFFFF);
            if let Some(notice) = command(id, code) {
                post(notice);
            }
        }
        WM_CLOSE => post(Notice::Close),
        WM_DPICHANGED => {
            // SAFETY: WM_DPICHANGED の LPARAM は Windows が勧める新しいウィンドウの矩形を指す。自分のウィンドウを動かす。
            unsafe {
                let suggested = *(lparam.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            post(Notice::DpiChanged);
        }
        WM_ACTIVATE => remember_focus(hwnd, wparam),
        // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}

/// コントロールの通知を操作にする。
fn command(id: i32, code: u32) -> Option<Notice> {
    match (id, code) {
        (SAVE, BN_CLICKED) => Some(Notice::Save),
        (CANCEL, BN_CLICKED) => Some(Notice::Close),
        (EXIT, BN_CLICKED) => Some(Notice::Exit),
        (PAUSE, BN_CLICKED) => Some(Notice::PauseChanged),
        _ => appearance_section::command(id, code),
    }
}

/// 前面でなくなるときにフォーカスのあるコントロールを覚え、前面に戻ったら戻す（初めは最初のコントロール）。
fn remember_focus(hwnd: HWND, wparam: WPARAM) {
    // SAFETY: 自分のウィンドウとその子のフォーカスを読み書きするだけ。
    unsafe {
        if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
            let focused = GetFocus();
            if IsChild(hwnd, focused).as_bool() {
                FOCUS.set(Some(focused));
            }
        } else {
            let target = FOCUS
                .get()
                .filter(|focused| IsChild(hwnd, *focused).as_bool())
                .or_else(|| GetNextDlgTabItem(hwnd, None, false).ok());
            let _ = SetFocus(target);
        }
    }
}

fn post(notice: Notice) {
    if let Some(link) = LINK.get() {
        // SAFETY: 値だけのメッセージを自分のスレッドのメインのウィンドウへポストする。
        let _ = unsafe {
            PostMessageW(
                Some(link.main),
                link.message,
                WPARAM(notice as usize),
                LPARAM(0),
            )
        };
    }
}

/// 子のコントロール `id` にメッセージを送る（同じスレッドなので直接呼ばれる）。
fn send(hwnd: HWND, id: i32, message: u32, wparam: WPARAM, lparam: LPARAM) -> isize {
    // SAFETY: 自分の子のコントロールへ、値か生きている書き込み先だけを持つメッセージを送る。
    unsafe {
        GetDlgItem(Some(hwnd), id)
            .map(|child| SendMessageW(child, message, Some(wparam), Some(lparam)).0)
            .unwrap_or(0)
    }
}

fn set_text(hwnd: HWND, id: i32, text: &str) {
    // SAFETY: 自分の子のコントロールに、生きている文字列を入れる。
    unsafe {
        if let Ok(child) = GetDlgItem(Some(hwnd), id) {
            let _ = SetWindowTextW(child, &HSTRING::from(text));
        }
    }
}

fn text(hwnd: HWND, id: i32) -> String {
    // SAFETY: 自分の子のコントロールの文字を、長さを測った書き込み先に読む。
    unsafe {
        GetDlgItem(Some(hwnd), id)
            .map(|child| {
                let mut buffer = vec![0u16; GetWindowTextLengthW(child) as usize + 1];
                let length = GetWindowTextW(child, &mut buffer) as usize;
                String::from_utf16_lossy(&buffer[..length])
            })
            .unwrap_or_default()
    }
}

//! タスクトレイのアイコンと右クリックメニュー（「一時停止」「設定」「終了」）。APP-R-1、APP-R-5、APP-R-8、APP-R-9、
//! APP-R-11、APP-R-13。アイコンのダブルクリックは「設定」と同じ（Q-APP-6 で決定。左クリック 1 回は何もしない）。
//!
//! トレイのウィンドウは表示しないトップレベルウィンドウで、ブロードキャスト（`TaskbarCreated`・
//! `WM_SETTINGCHANGE`・`WM_DISPLAYCHANGE`・`WM_ENDSESSION`）も受ける（構成 5.3）。選ばれた操作と受けた知らせは
//! `Notice` にしてメインのウィンドウへ渡し、何をするかは `event_loop` が決める。

use std::cell::Cell;
use std::sync::OnceLock;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{LIM_SMALL, LoadIconMetric};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_MESSAGE,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, ChangeWindowMessageFilterEx, CreatePopupMenu, DefWindowProcW, DestroyMenu,
    DestroyWindow, GetCursorPos, HICON, MENU_ITEM_FLAGS, MF_CHECKED, MF_SEPARATOR, MF_STRING,
    MSGFLT_ALLOW, PostMessageW, RegisterWindowMessageW, SendMessageW, SetForegroundWindow,
    SetMenuDefaultItem, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP,
    WM_CONTEXTMENU, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_ENDSESSION, WM_LBUTTONDBLCLK, WM_NULL,
    WM_RBUTTONUP, WM_SETTINGCHANGE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Owned, PCWSTR, Result, w};

use crate::window;

/// アイコンの操作を受けるメッセージ。
const WM_APP_TRAY: u32 = WM_APP + 1;
const ICON_ID: u32 = 1;
/// 見た目ごとのアイコンのリソース ID（`jockey.rc`。1 は exe のアイコンも兼ねる）。
const SHOWING_ICON: u16 = 1;
const PAUSED_ICON: u16 = 2;

/// トレイからメインのウィンドウへ渡す知らせ。`WPARAM` に入れて運ぶ。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    /// メニューの「一時停止」（APP-R-5）。
    TogglePause = 1,
    /// メニューの「設定」とアイコンのダブルクリック（APP-R-9）。
    OpenSettings,
    /// メニューの「終了」（APP-R-11）。
    Exit,
    /// Windows の設定・モニタの構成・DPI が変わった（ダブルクリックの値と、作業領域と DPI を含むモニタの一覧を
    /// 読み直す。構成 5.3）。
    SettingChange,
    /// サインアウト・シャットダウンで終わる（確認を出さない。APP-R-16）。送ってから戻るまでに片付ける。
    EndSession,
}

impl Notice {
    const ALL: [Self; 5] = [
        Self::TogglePause,
        Self::OpenSettings,
        Self::Exit,
        Self::SettingChange,
        Self::EndSession,
    ];

    pub(crate) fn from_wparam(wparam: WPARAM) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|notice| *notice as usize == wparam.0)
    }
}

/// トレイの見た目（APP-R-8、APP-INV-4）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Showing,
    Paused,
}

/// 見た目ごとのアイコンのハンドル。持ち主は `Tray`。
#[derive(Clone, Copy)]
struct Icons {
    showing: HICON,
    paused: HICON,
}

impl Icons {
    fn of(self, look: Look) -> HICON {
        match look {
            Look::Showing => self.showing,
            Look::Paused => self.paused,
        }
    }
}

/// トレイのウィンドウ手続きが使う状態。メインスレッドでだけ使う。
#[derive(Clone, Copy)]
struct Link {
    main: HWND,
    message: u32,
    look: Look,
    icons: Icons,
}

thread_local! {
    static LINK: Cell<Option<Link>> = const { Cell::new(None) };
}

/// 表示中のトレイアイコン。落とすとアイコンを消す。
pub(crate) struct Tray {
    hwnd: HWND,
    /// `Link::icons` の持ち主。トレイからアイコンを消した後（`drop` の後）に壊れる。
    _icons: [Owned<HICON>; 2],
}

/// アイコンを出す。知らせは `main` に `message`（`WPARAM` が `Notice`）で渡す。
pub(crate) fn create(main: HWND, message: u32) -> Result<Tray> {
    let showing = load_icon(SHOWING_ICON)?;
    let paused = load_icon(PAUSED_ICON)?;
    let icons = Icons {
        showing: *showing,
        paused: *paused,
    };
    let hwnd = window::create(
        w!("JocKeyTray"),
        Some(procedure),
        WS_EX_TOOLWINDOW,
        WS_POPUP,
        None,
    )?;
    let tray = Tray {
        hwnd,
        _icons: [showing, paused],
    };
    // 管理者として動くときも、普通の権限のエクスプローラーからの作り直しの知らせを通す（UIPI）。
    // SAFETY: 自分のウィンドウの、1 つのメッセージの受け入れの設定を変える。通せなくても、作り直しの後に出し直せないだけ。
    let _ = unsafe { ChangeWindowMessageFilterEx(hwnd, taskbar_created(), MSGFLT_ALLOW, None) };
    let link = Link {
        main,
        message,
        look: Look::Showing,
        icons,
    };
    LINK.set(Some(link));
    notify(hwnd, NIM_ADD, link)?;
    Ok(tray)
}

/// exe のアイコンのリソース `id` を、トレイの小さいアイコンの大きさ（DPI に合わせた `SM_CXSMICON`）で読む。
fn load_icon(id: u16) -> Result<Owned<HICON>> {
    // SAFETY: 自分の exe のリソースを ID（MAKEINTRESOURCE）で読む。読んだアイコンは共有でないので Owned で壊す。
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let icon = LoadIconMetric(Some(instance), PCWSTR(usize::from(id) as _), LIM_SMALL)?;
        Ok(Owned::new(icon))
    }
}

impl Tray {
    /// 一時停止中かどうかの見た目に変える（APP-R-8）。メニューのチェックもこれに従う。
    pub(crate) fn set_look(&mut self, look: Look) {
        if let Some(link) = LINK.get().filter(|link| link.look != look) {
            let link = Link { look, ..link };
            LINK.set(Some(link));
            let _ = notify(self.hwnd, NIM_MODIFY, link);
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        LINK.set(None);
        let data = icon_data(self.hwnd);
        // SAFETY: 埋めた構造体でアイコンを消し、自分のウィンドウを作ったスレッド（メインスレッド）で壊す。
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: ICON_ID,
        ..Default::default()
    }
}

/// `text` を終端の 0 を残して詰める（入りきらない分は切る）。
fn copy_text(field: &mut [u16], text: &str) {
    let room = field.len().saturating_sub(1);
    text.encode_utf16()
        .take(room)
        .zip(field.iter_mut())
        .for_each(|(unit, slot)| *slot = unit);
}

/// アイコンを `link.look` の見た目で足す（`NIM_ADD`）か変える（`NIM_MODIFY`）。
fn notify(hwnd: HWND, message: NOTIFY_ICON_MESSAGE, link: Link) -> Result<()> {
    let tip = match link.look {
        Look::Showing => "JocKey",
        Look::Paused => "JocKey（一時停止中）",
    };
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = WM_APP_TRAY;
    data.hIcon = link.icons.of(link.look);
    copy_text(&mut data.szTip, tip);
    // SAFETY: 埋めた構造体を渡す。アイコンは `Tray` が持っていて、まだ壊れていない。
    unsafe { Shell_NotifyIconW(message, &data) }.ok()
}

/// エクスプローラーが作り直したときにブロードキャストされるメッセージ。
fn taskbar_created() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: 静的な文字列を渡してメッセージの番号を得る。
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let link = LINK.get();
    match (message, link) {
        (WM_APP_TRAY, Some(link))
            if matches!(lparam.0 as u32 & 0xFFFF, WM_RBUTTONUP | WM_CONTEXTMENU) =>
        {
            if let Some(notice) = show_menu(hwnd, link.look) {
                post(link, notice);
            }
        }
        (WM_APP_TRAY, Some(link)) if lparam.0 as u32 & 0xFFFF == WM_LBUTTONDBLCLK => {
            post(link, Notice::OpenSettings);
        }
        // 表示しないウィンドウなので、DPI の変化で大きさを変える必要はない
        (WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_DPICHANGED, Some(link)) => {
            post(link, Notice::SettingChange);
        }
        (WM_ENDSESSION, Some(link)) if wparam.0 != 0 => {
            // 戻ると終わらされうるので、戻る前に片付けさせる（送り先は同じスレッドなので直接呼ばれる）
            let notice = WPARAM(Notice::EndSession as usize);
            // SAFETY: 自分のスレッドのメインのウィンドウへ値だけのメッセージを送る。
            unsafe { SendMessageW(link.main, link.message, Some(notice), None) };
        }
        (m, Some(link)) if m == taskbar_created() => {
            let _ = notify(hwnd, NIM_ADD, link);
        }
        // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}

/// カーソルの位置にメニューを出し、選ばれた項目を返す。「一時停止」は一時停止中にチェックを付ける（APP-R-8）。
/// 項目の順序は app-control.md のルールの順（一時停止 APP-R-5・設定 APP-R-9・終了 APP-R-11）。
fn show_menu(hwnd: HWND, look: Look) -> Option<Notice> {
    let pause_flags = match look {
        Look::Showing => MF_STRING,
        Look::Paused => MF_STRING | MF_CHECKED,
    };
    let item = |flags: MENU_ITEM_FLAGS, notice: Notice, text| (flags, notice as usize, text);
    let items = [
        item(pause_flags, Notice::TogglePause, w!("一時停止")),
        item(MF_STRING, Notice::OpenSettings, w!("設定")),
        (MF_SEPARATOR, 0, PCWSTR::null()),
        item(MF_STRING, Notice::Exit, w!("終了")),
    ];
    // SAFETY: メニューを作って出し、閉じたら消す。前面にしておかないと外を押しても閉じない。
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let mut cursor = POINT::default();
        let chosen = items
            .into_iter()
            .try_for_each(|(flags, id, text)| AppendMenuW(menu, flags, id, text))
            // ダブルクリックと同じ項目を太字にする
            .and_then(|()| SetMenuDefaultItem(menu, Notice::OpenSettings as u32, 0))
            .and_then(|()| GetCursorPos(&mut cursor))
            .map(|()| {
                let _ = SetForegroundWindow(hwnd);
                let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY;
                let chosen = TrackPopupMenu(menu, flags, cursor.x, cursor.y, None, hwnd, None);
                let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
                chosen.0 as usize
            });
        let _ = DestroyMenu(menu);
        chosen.ok().and_then(|id| Notice::from_wparam(WPARAM(id)))
    }
}

/// 値だけのメッセージを自分のスレッドのメインのウィンドウへポストする。
fn post(link: Link, notice: Notice) {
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

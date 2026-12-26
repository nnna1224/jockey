//! 設定ウィンドウの F4 の節（R1）：表示先のモニタ・表示する隅・文字サイズ（APP-R-15、S-APR-1、APR-R-1、APR-R-2、APR-R-6）。
//! 値の検証は `jockey_app` の型に任せ（`TextSize::from_input`、`MonitorLayout::target`）、ここは欄との受け渡しだけをする。

use jockey_app::{
    Anchor, AppearanceSettings, Monitor, MonitorId, MonitorLayout, MonitorRef, TextSize,
};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::{
    BST_CHECKED, CheckRadioButton, EM_SETLIMITTEXT, UDM_SETBUDDY, UDM_SETPOS32, UDM_SETRANGE32,
    UDS_ALIGNRIGHT, UDS_ARROWKEYS, UDS_NOTHOUSANDS, UDS_SETBUDDYINT, UPDOWN_CLASS, WC_BUTTON,
    WC_COMBOBOX, WC_EDIT, WC_STATIC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BN_CLICKED, BS_AUTORADIOBUTTON, BS_GROUPBOX, CB_ADDSTRING, CB_GETCURSEL,
    CB_RESETCONTENT, CB_SETCURSEL, CBN_SELCHANGE, CBS_DROPDOWNLIST, EN_CHANGE, EN_KILLFOCUS,
    ES_NUMBER, GetDlgItem, WS_EX_CLIENTEDGE, WS_GROUP, WS_VSCROLL,
};
use windows::core::{HSTRING, w};

use super::{Control, MARGIN, Notice, TAB_GROUP, WIDTH, send, set_text, text};

const MONITOR_LABEL: i32 = 100;
const MONITOR: i32 = 101;
const CORNER_GROUP: i32 = 102;
/// 隅のラジオボタン。`ANCHORS` と同じ順に並べる（矢印キーで移る順）。
const CORNERS: [i32; 4] = [103, 104, 105, 106];
const ANCHORS: [Anchor; 4] = [
    Anchor::TopLeft,
    Anchor::TopRight,
    Anchor::BottomLeft,
    Anchor::BottomRight,
];
const SIZE_LABEL: i32 = 107;
const SIZE: i32 = 108;
const SIZE_SPIN: i32 = 109;
const SIZE_RANGE: i32 = 110;

/// 節の高さ（DIP）。
pub(super) const HEIGHT: i32 = 134;
const FIELD_X: i32 = 128;
const RADIO: i32 = BS_AUTORADIOBUTTON;
const COLUMN: i32 = WIDTH / 2;

/// 節のコントロール（節の上端からの位置。DIP）。ラベルの「(&M)」などは Alt+文字で次の欄へ移る。
pub(super) const CONTROLS: [Control; 11] = [
    Control::new(
        MONITOR_LABEL,
        WC_STATIC,
        w!("表示先のモニタ(&M)"),
        0,
        (MARGIN, 4, FIELD_X - MARGIN, 16),
    ),
    Control::new(
        MONITOR,
        WC_COMBOBOX,
        w!(""),
        CBS_DROPDOWNLIST | WS_VSCROLL.0 as i32 | TAB_GROUP,
        (FIELD_X, 0, WIDTH - MARGIN - FIELD_X, 200),
    ),
    Control::new(
        CORNER_GROUP,
        WC_BUTTON,
        w!("表示する隅(&C)"),
        BS_GROUPBOX | WS_GROUP.0 as i32,
        (MARGIN, 33, WIDTH - 2 * MARGIN, 70),
    ),
    Control::new(
        CORNERS[0],
        WC_BUTTON,
        w!("左上"),
        RADIO | TAB_GROUP,
        (MARGIN + 12, 53, 150, 20),
    ),
    Control::new(
        CORNERS[1],
        WC_BUTTON,
        w!("右上"),
        RADIO,
        (COLUMN, 53, 150, 20),
    ),
    Control::new(
        CORNERS[2],
        WC_BUTTON,
        w!("左下"),
        RADIO,
        (MARGIN + 12, 76, 150, 20),
    ),
    Control::new(
        CORNERS[3],
        WC_BUTTON,
        w!("右下"),
        RADIO,
        (COLUMN, 76, 150, 20),
    ),
    Control::new(
        SIZE_LABEL,
        WC_STATIC,
        w!("文字サイズ（pt）(&S)"),
        WS_GROUP.0 as i32,
        (MARGIN, 115, FIELD_X - MARGIN, 16),
    ),
    Control {
        ex_style: WS_EX_CLIENTEDGE,
        ..Control::new(SIZE, WC_EDIT, w!(""), ES_NUMBER | TAB_GROUP, SIZE_FIELD)
    },
    // 位置は `after_layout` が欄の右に付ける
    Control::new(
        SIZE_SPIN,
        UPDOWN_CLASS,
        w!(""),
        (UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS | UDS_NOTHOUSANDS) as i32,
        (0, 0, 0, 0),
    ),
    Control::new(
        SIZE_RANGE,
        WC_STATIC,
        w!("8〜96"),
        0,
        (FIELD_X + 72, 115, 80, 16),
    ),
];
const SIZE_FIELD: (i32, i32, i32, i32) = (FIELD_X, 111, 64, 23);

/// 欄と値の対応。
pub(super) struct AppearanceSection {
    /// 表示先の選択肢（コンボボックスの並び順）。
    choices: Vec<MonitorRef>,
    /// 文字サイズの欄の直前の有効な値（数値でない入力のときに戻す値。APR-R-2）。
    committed: TextSize,
}

impl AppearanceSection {
    /// 欄に `appearance` を入れる。
    pub(super) fn fill(
        window: HWND,
        appearance: &AppearanceSettings,
        monitors: &MonitorLayout,
    ) -> Self {
        let range = (TextSize::MIN as usize, TextSize::MAX as isize);
        send(
            window,
            SIZE,
            EM_SETLIMITTEXT,
            WPARAM(TextSize::MAX.to_string().len()),
            LPARAM(0),
        );
        send(
            window,
            SIZE_SPIN,
            UDM_SETRANGE32,
            WPARAM(range.0),
            LPARAM(range.1),
        );
        let corner = ANCHORS
            .iter()
            .position(|anchor| *anchor == appearance.anchor)
            .unwrap_or(0);
        // SAFETY: 自分の子のラジオボタンの 1 つにチェックを付ける。
        let _ = unsafe { CheckRadioButton(window, CORNERS[0], CORNERS[3], CORNERS[corner]) };
        let mut section = Self {
            choices: Vec::new(),
            committed: appearance.text_size,
        };
        section.show_monitors(window, &appearance.monitor, monitors);
        section.show_size(window);
        section
    }

    /// 欄の値。文字サイズは入力中の文字を `TextSize::from_input` で読む（範囲の端で止め、数値でなければ直前の値）。
    pub(super) fn read(&self, window: HWND) -> AppearanceSettings {
        let selected =
            usize::try_from(send(window, MONITOR, CB_GETCURSEL, WPARAM(0), LPARAM(0))).ok();
        let checked = |id: &i32| {
            send(window, *id, BM_GETCHECK, WPARAM(0), LPARAM(0)) == BST_CHECKED.0 as isize
        };
        AppearanceSettings {
            monitor: selected
                .and_then(|index| self.choices.get(index))
                .cloned()
                .unwrap_or_default(),
            anchor: CORNERS
                .iter()
                .position(checked)
                .map_or_else(Anchor::default, |index| ANCHORS[index]),
            text_size: TextSize::from_input(&text(window, SIZE), self.committed),
        }
    }

    /// 文字サイズの欄を、読んだ値の表記に直す（APR-R-1：範囲の端で止まる。APR-R-2：直前の値に戻す）。
    pub(super) fn commit(&mut self, window: HWND) {
        self.committed = self.read(window).text_size;
        if text(window, SIZE) != self.committed.pt().to_string() {
            self.show_size(window);
        }
    }

    /// 接続中のモニタが変わった：選んでいた値を保って選択肢を作り直す。
    pub(super) fn set_monitors(&mut self, window: HWND, monitors: &MonitorLayout) {
        let selected = self.read(window).monitor;
        self.show_monitors(window, &selected, monitors);
    }

    /// 主モニタ（Windows の設定に従う）・接続中の各モニタ・選んだモニタが接続されていなければそのモニタ（APR-R-6）。
    fn show_monitors(&mut self, window: HWND, selected: &MonitorRef, monitors: &MonitorLayout) {
        let missing = match selected {
            MonitorRef::Monitor(id) if monitors.target(selected).substituted => Some((
                selected.clone(),
                format!("{}（未接続：主モニタに表示）", name(id)),
            )),
            _ => None,
        };
        let choices: Vec<(MonitorRef, String)> =
            std::iter::once((MonitorRef::Primary, "主モニタ".to_owned()))
                .chain(monitors.monitors().enumerate().map(|(index, monitor)| {
                    (
                        MonitorRef::Monitor(monitor.id.clone()),
                        label(monitor, index == 0),
                    )
                }))
                .chain(missing)
                .collect();
        send(window, MONITOR, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        for (_, text) in &choices {
            let text = HSTRING::from(text.as_str());
            send(
                window,
                MONITOR,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(text.as_ptr() as isize),
            );
        }
        let index = choices
            .iter()
            .position(|(choice, _)| choice == selected)
            .unwrap_or(0);
        send(window, MONITOR, CB_SETCURSEL, WPARAM(index), LPARAM(0));
        self.choices = choices.into_iter().map(|(choice, _)| choice).collect();
    }

    fn show_size(&self, window: HWND) {
        set_text(window, SIZE, &self.committed.pt().to_string());
        send(
            window,
            SIZE_SPIN,
            UDM_SETPOS32,
            WPARAM(0),
            LPARAM(self.committed.pt() as isize),
        );
    }
}

/// 配置の後で、上下のボタンを文字サイズの欄の右に付け直す（欄はその分だけ狭まる）。
pub(super) fn after_layout(window: HWND) {
    // SAFETY: 自分の子の欄を読むだけ。
    if let Ok(field) = unsafe { GetDlgItem(Some(window), SIZE) } {
        send(
            window,
            SIZE_SPIN,
            UDM_SETBUDDY,
            WPARAM(field.0 as usize),
            LPARAM(0),
        );
    }
}

/// 欄の通知を操作にする。
pub(super) fn command(id: i32, code: u32) -> Option<Notice> {
    match (id, code) {
        (MONITOR, CBN_SELCHANGE) | (SIZE, EN_CHANGE) => Some(Notice::Edited),
        (SIZE, EN_KILLFOCUS) => Some(Notice::Commit),
        (id, BN_CLICKED) if CORNERS.contains(&id) => Some(Notice::Edited),
        _ => None,
    }
}

/// モニタの名前（`\\.\DISPLAY1` → `DISPLAY1`）。
fn name(id: &MonitorId) -> &str {
    id.as_str().trim_start_matches(r"\\.\")
}

/// 接続中のモニタの選択肢：名前と作業領域の大きさ（物理ピクセル）。
fn label(monitor: &Monitor, is_primary: bool) -> String {
    let size = monitor.work_area.size;
    let primary = if is_primary { "・主モニタ" } else { "" };
    format!(
        "{}（{} × {}{primary}）",
        name(&monitor.id),
        size.width,
        size.height
    )
}

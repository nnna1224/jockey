//! 入力スレッドの本体：メッセージ専用ウィンドウで WM_INPUT を受け、`Event` にして積む（ADR-0004、ADR-0006）。

use std::sync::mpsc::Sender;

use jockey_app::{Event, Key, KeyEvent, MainKey, Modifier, Point, PressedButtons, PressedKeys};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, HKL, MAPVK_VK_TO_CHAR, MapVirtualKeyExW,
    ToUnicodeEx,
};
use windows::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICE_FLAGS, RAWINPUTHEADER,
    RID_INPUT, RIDEV_INPUTSINK, RIDEV_REMOVE, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
    RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW, GetSystemMetrics,
    GetWindowThreadProcessId, HWND_MESSAGE, MSG, SM_SWAPBUTTON, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_CLOSE, WM_INPUT,
};
use windows::core::{Result, w};

use super::keys::classify;
use super::mouse::{BUTTON_KEYS, Wheel, primary};
use super::{Outbox, WM_APP_SNAPSHOT, Window};
use crate::{clock, window};

const RI_KEY_BREAK: u16 = 0x1;
const VK_SHIFT: usize = 0x10;
const VK_CAPITAL: usize = 0x14;
/// ToUnicodeEx の「キーボードの状態を変えない」（ADR-0004 の 8）。
const KEEP_KEYBOARD_STATE: u32 = 0x4;

/// スレッドの入口。準備（ウィンドウと登録）の結果を `ready` で返し、閉じるまでメッセージを受ける。
pub(super) fn run(outbox: Outbox, ready: Sender<Result<Window>>) {
    match prepare() {
        Ok(hwnd) => {
            if ready.send(Ok(Window::of(hwnd))).is_ok() {
                receive(hwnd, outbox);
            }
            // SAFETY: このスレッドで作ったウィンドウを、このスレッドで壊す。
            let _ = unsafe { DestroyWindow(hwnd) };
        }
        Err(error) => {
            let _ = ready.send(Err(error));
        }
    }
}

fn prepare() -> Result<HWND> {
    let hwnd = window::create(
        w!("JocKeyInput"),
        Some(window::default_procedure),
        WINDOW_EX_STYLE::default(),
        WINDOW_STYLE::default(),
        Some(HWND_MESSAGE),
    )?;
    register(hwnd, RIDEV_INPUTSINK)
        .map(|()| hwnd)
        .inspect_err(|_| {
            // SAFETY: 作ったばかりの自分のウィンドウを壊す。
            let _ = unsafe { DestroyWindow(hwnd) };
        })
}

/// キーボード（0x01/0x06）とマウス（0x01/0x02）を登録する。外すときは `RIDEV_REMOVE`（宛先は持たない）。
fn register(hwnd: HWND, flags: RAWINPUTDEVICE_FLAGS) -> Result<()> {
    let target = if flags == RIDEV_REMOVE {
        HWND::default()
    } else {
        hwnd
    };
    let device = |usage| RAWINPUTDEVICE {
        usUsagePage: 0x01,
        usUsage: usage,
        dwFlags: flags,
        hwndTarget: target,
    };
    let devices = [device(0x06), device(0x02)];
    // SAFETY: 値だけの構造体の配列と、その要素の大きさを渡す。
    unsafe { RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32) }
}

fn receive(hwnd: HWND, mut outbox: Outbox) {
    let mut translator = Translator::default();
    let mut message = MSG::default();
    // SAFETY: このスレッドのメッセージを受ける。-1（失敗）と 0（WM_QUIT）で抜ける。
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        match message.message {
            WM_INPUT => {
                let at = clock::from_message_time(message.time);
                let handle = HRAWINPUT(message.lParam.0 as *mut _);
                for event in translator.translate(handle, message.pt) {
                    outbox.push(event, at);
                }
            }
            WM_APP_SNAPSHOT => {
                let pressed = Event::Pressed {
                    keys: pressed_keys(),
                    buttons: pressed_buttons(),
                };
                outbox.push(pressed, clock::now());
            }
            WM_CLOSE if message.hwnd == hwnd => {
                let _ = register(hwnd, RIDEV_REMOVE);
                return;
            }
            _ => {}
        }
        // SAFETY: 受けたメッセージを配る（WM_INPUT は既定の手続きが後片付けをする）。
        unsafe { DispatchMessageW(&message) };
    }
}

/// 入力スレッドだけが持つ変換の状態。
#[derive(Default)]
struct Translator {
    /// 左右の Shift の押下（文字を求める状態配列に使う。ADR-0004 の 8）。
    shift: [bool; 2],
    wheel: Wheel,
}

impl Translator {
    /// `cursor` はメッセージが作られたときのカーソルの位置（押した位置。MOU-R-16）。
    fn translate(&mut self, handle: HRAWINPUT, cursor: POINT) -> Vec<Event> {
        let Some(raw) = read(handle) else {
            return Vec::new();
        };
        match raw.header.dwType {
            // SAFETY: dwType がキーボードなので、共用体のキーボードの欄が有効。
            t if t == RIM_TYPEKEYBOARD.0 => {
                self.key(unsafe { raw.data.keyboard }).into_iter().collect()
            }
            t if t == RIM_TYPEMOUSE.0 => {
                // SAFETY: dwType がマウスなので、共用体のマウスの欄が有効。
                let buttons = unsafe { raw.data.mouse.Anonymous.Anonymous };
                if buttons.usButtonFlags == 0 {
                    return Vec::new(); // 移動だけ（MOU-INV-7）
                }
                let position = Point::new(cursor.x, cursor.y);
                self.wheel
                    .inputs(
                        buttons.usButtonFlags,
                        buttons.usButtonData,
                        swapped(),
                        position,
                    )
                    .into_iter()
                    .map(Event::Mouse)
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    fn key(&mut self, raw: windows::Win32::UI::Input::RAWKEYBOARD) -> Option<Event> {
        let layout = foreground_layout();
        let key = classify(raw.VKey, raw.MakeCode, raw.Flags, |vk| cap_of(vk, layout))?;
        let down = raw.Flags & RI_KEY_BREAK == 0;
        if let Key::Modifier(Modifier::Shift, side) = key {
            self.shift[side as usize] = down;
        }
        Some(Event::Key(if !down {
            KeyEvent::up(key)
        } else if let Key::Main(MainKey::Character(_)) = key {
            let shift = self.shift.contains(&true);
            KeyEvent::down(key, typed_char(raw.VKey, raw.MakeCode, shift, layout))
        } else {
            KeyEvent::down(key, None)
        }))
    }
}

fn read(handle: HRAWINPUT) -> Option<RAWINPUT> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: キーボードとマウスの RAWINPUT が収まる大きさのバッファと、その大きさを渡す。
    let copied = unsafe {
        GetRawInputData(
            handle,
            RID_INPUT,
            Some((&raw mut raw).cast()),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    (copied != u32::MAX).then_some(raw)
}

/// 前面のウィンドウのスレッドの配列（ADR-0004 の 8）。
fn foreground_layout() -> HKL {
    // SAFETY: 引数だけの読み取り。前面のウィンドウが無ければ 0 のスレッド（自分）の配列になる。
    unsafe { GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None)) }
}

/// 記号・テンキーのキー名に使う、修飾なしの文字（デッドキーの印のビットは落とす）。
fn cap_of(vk: u16, layout: HKL) -> Option<char> {
    // SAFETY: 引数だけの配列の表の読み取り。
    let mapped =
        unsafe { MapVirtualKeyExW(u32::from(vk), MAPVK_VK_TO_CHAR, Some(layout)) } & 0x7FFF;
    char::from_u32(mapped)
        .filter(|c| !c.is_control())
        .map(|c| c.to_ascii_uppercase())
}

/// 押した瞬間の配列・Shift・Caps Lock で入力される文字（KEY-R-2、KEY-INV-16）。決まらなければ `None`。
fn typed_char(vk: u16, make: u16, shift: bool, layout: HKL) -> Option<char> {
    let mut state = [0u8; 256];
    if shift {
        state[VK_SHIFT] = 0x80;
    }
    // SAFETY: 引数だけの読み取り。下位ビットが Caps Lock のトグル。
    if unsafe { GetKeyState(VK_CAPITAL as i32) } & 1 != 0 {
        state[VK_CAPITAL] = 0x01;
    }
    let mut buffer = [0u16; 8];
    // SAFETY: 状態配列とバッファを渡す。0x4 で前面アプリのキーボードの状態（デッドキー）を変えない。
    let written = unsafe {
        ToUnicodeEx(
            u32::from(vk),
            u32::from(make),
            &state,
            &mut buffer,
            KEEP_KEYBOARD_STATE,
            Some(layout),
        )
    };
    let written = usize::try_from(written).ok()?; // 負はデッドキー
    let mut chars = char::decode_utf16(buffer.get(..written)?.iter().copied());
    match (chars.next(), chars.next()) {
        (Some(Ok(c)), None) if !c.is_control() => Some(c),
        _ => None,
    }
}

/// OS 上でいま押されているキー（OV-R-7、ADR-0004 の 7）。左右のない修飾キーの仮想キーは左右つきで読む。
fn pressed_keys() -> PressedKeys {
    let layout = foreground_layout();
    (0x01..=0xFEu16)
        .filter(|vk| !matches!(vk, 0x10..=0x12))
        // SAFETY: 引数だけの読み取り。最上位ビットが押下中。
        .filter(|&vk| unsafe { GetAsyncKeyState(i32::from(vk)) } < 0)
        .filter_map(|vk| classify(vk, 0, 0, |vk| cap_of(vk, layout)))
        .collect()
}

/// OS 上でいま押されているボタン（OV-R-7、MOU-R-13）。`GetAsyncKeyState` は物理ボタンを読むので、入れ替えを直す。
fn pressed_buttons() -> PressedButtons {
    let swapped = swapped();
    BUTTON_KEYS
        .iter()
        // SAFETY: 引数だけの読み取り。最上位ビットが押下中。
        .filter(|&&(vk, _)| unsafe { GetAsyncKeyState(i32::from(vk)) } < 0)
        .map(|&(_, button)| primary(button, swapped))
        .collect()
}

/// 主・副ボタンを入れ替えているか（OV-R-12）。
fn swapped() -> bool {
    // SAFETY: 引数だけのシステム設定の読み取り。
    unsafe { GetSystemMetrics(SM_SWAPBUTTON) != 0 }
}

//! 束ねる上位：メッセージループ、キューの取り出し、`Engine` の呼び出し、`Effect` の実行、タイマー（構成 7・8 節）。

use std::cell::RefCell;

use jockey_app::{Effect, Engine, Event, Millis};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, KillTimer, MSG,
    SetTimer, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_TIMER,
};
use windows::core::w;

use crate::failure::{Failure, at};
use crate::input::{self, InputGuard};
use crate::overlay::{self, Overlay};
use crate::{clock, system, tray, window};

/// 入力スレッドがキューに積んだことを知らせるメッセージ（ADR-0006 の 4）。
const WM_APP_INPUT: u32 = WM_APP + 1;
const TIMER_ID: usize = 1;

/// メインスレッドだけが持つ状態（ADR-0006 の 2）。
struct App {
    main: HWND,
    engine: Engine,
    input: InputGuard,
    overlay: Overlay,
}

thread_local! {
    /// ウィンドウ手続きから `App` に届くための置き場。メインスレッドでだけ使う。
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// 起動の順序（構成 8 節の R1 の分）で準備し、終了を選ぶまでメッセージを配る。
pub(crate) fn run() -> Result<(), Failure> {
    let main = window::create(
        w!("JocKeyMain"),
        Some(procedure),
        WINDOW_EX_STYLE::default(),
        WINDOW_STYLE::default(),
        Some(HWND_MESSAGE),
    )
    .map_err(at("メインのウィンドウを作る"))?;
    let result = start(main).map(|tray| {
        let mut message = MSG::default();
        // SAFETY: このスレッドのメッセージを受けて配る。-1（失敗）と 0（WM_QUIT）で抜ける。
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            // SAFETY: 受けたメッセージを配る。
            unsafe { DispatchMessageW(&message) };
        }
        // 入力スレッドを止めてから（InputGuard の Drop）、表示とトレイを片付ける
        drop(APP.take());
        drop(tray);
    });
    // SAFETY: 自分のウィンドウを、作ったスレッドで壊す。
    let _ = unsafe { DestroyWindow(main) };
    result
}

/// `Engine`・表示・トレイ・入力スレッドを用意し、初期の `Effect` を実行する。
fn start(main: HWND) -> Result<tray::Tray, Failure> {
    let (engine, effects) = Engine::new(clock::now());
    let overlay = overlay::create().map_err(at("表示のウィンドウを作る"))?;
    let tray = tray::create().map_err(at("タスクトレイにアイコンを出す"))?;
    // 押下の一覧は入力スレッドがないと頼めないので、初期の Effect はこの後に実行する（構成 8 節の 6）
    let input = input::start(main, WM_APP_INPUT).map_err(at("キーとマウスの入力を受け取る"))?;
    let mut app = App {
        main,
        engine,
        input,
        overlay,
    };
    let redraw = apply(&app.input, effects);
    app.refresh(redraw);
    APP.set(Some(app));
    Ok(tray)
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_APP_INPUT => with_app(App::on_input),
        WM_TIMER if wparam.0 == TIMER_ID => with_app(App::on_tick),
        // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}

/// 置き場の `App` を使う。準備の前と片付けの後は何もしない。
fn with_app(handle: fn(&mut App)) {
    APP.with(|cell| {
        if let Ok(mut app) = cell.try_borrow_mut()
            && let Some(app) = app.as_mut()
        {
            handle(app);
        }
    });
}

/// `Effect` を実行し、描き直しが要るかを返す。
fn apply(input: &InputGuard, effects: Vec<Effect>) -> bool {
    effects
        .into_iter()
        .fold(false, |redraw, effect| match effect {
            Effect::Redraw => true,
            Effect::RequestPressedSnapshot => {
                input.request_pressed_snapshot();
                redraw
            }
        })
}

impl App {
    /// キューが空になるまで取り出し、イベントの時刻で `Engine` に渡す（構成 7 節）。
    fn on_input(&mut self) {
        let mut redraw = false;
        for queued in self.input.drain() {
            let effects = self.engine.handle(queued.event, queued.at);
            redraw |= apply(&self.input, effects);
        }
        self.refresh(redraw);
    }

    fn on_tick(&mut self) {
        let effects = self.engine.handle(Event::Tick, clock::now());
        let redraw = apply(&self.input, effects);
        self.refresh(redraw);
    }

    /// 要るときだけ描き直し、次の期限でタイマーを掛け直す（NFR-2）。
    fn refresh(&mut self, redraw: bool) {
        let now = clock::now();
        if redraw {
            let frame = self.engine.frame(now);
            // 描けなかったときは古い表示を残さず隠す。次の入力やタイマーで描き直す
            if system::snapshot()
                .and_then(|system| self.overlay.draw(&frame, &system))
                .is_err()
            {
                self.overlay.hide();
            }
        }
        self.schedule(now);
    }

    fn schedule(&self, now: Millis) {
        match self.engine.next_deadline(now) {
            Some(deadline) => {
                let delay = u32::try_from(deadline.since(now).as_ms()).unwrap_or(u32::MAX);
                // SAFETY: 自分のウィンドウのタイマーを掛け直す（同じ ID なら置き換わる）。
                unsafe { SetTimer(Some(self.main), TIMER_ID, delay.max(1), None) };
            }
            None => {
                // SAFETY: 自分のウィンドウのタイマーを止める（掛かっていなければ失敗が返るだけ）。
                let _ = unsafe { KillTimer(Some(self.main), TIMER_ID) };
            }
        }
    }
}

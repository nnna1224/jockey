//! 束ねる上位：メッセージループ、キューの取り出し、`Engine` の呼び出し、`Effect` の実行、タイマー（構成 7・8 節）。

use std::cell::RefCell;

use jockey_app::{Effect, Engine, Event, Millis, SystemInfo, UiCommand, settings_doc};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, KillTimer, MSG,
    PostMessageW, PostQuitMessage, SetTimer, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_TIMER,
};

use crate::already_running;
use crate::exit_confirm::{self, Answer};
use crate::failure::{Failure, at};
use crate::input::{self, InputGuard};
use crate::instance::{self, WM_APP_SECOND_INSTANCE};
use crate::overlay::{self, Overlay};
use crate::tray::{self, Look, Notice, Tray};
use crate::{clock, system, window};

/// 入力スレッドがキューに積んだことを知らせるメッセージ（ADR-0006 の 4）。
const WM_APP_INPUT: u32 = WM_APP + 1;
/// トレイからの知らせ（`WPARAM` が `tray::Notice`）。
const WM_APP_TRAY: u32 = WM_APP + 3;
const TIMER_ID: usize = 1;

/// メインスレッドだけが持つ状態（ADR-0006 の 2）。落とす順（入力 → 表示 → トレイ）で片付ける。
struct App {
    main: HWND,
    engine: Engine,
    input: InputGuard,
    overlay: Overlay,
    tray: Tray,
}

thread_local! {
    /// ウィンドウ手続きから `App` に届くための置き場。メインスレッドでだけ使う。
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// 起動の順序（構成 8 節）で準備し、終了するまでメッセージを配る。二重起動の判定は呼ぶ側が済ませている。
pub(crate) fn run() -> Result<(), Failure> {
    let main = window::create(
        instance::MAIN_CLASS,
        Some(procedure),
        WINDOW_EX_STYLE::default(),
        WINDOW_STYLE::default(),
        Some(HWND_MESSAGE),
    )
    .map_err(at("メインのウィンドウを作る"))?;
    let result = start(main).map(|app| {
        APP.set(Some(app));
        let mut message = MSG::default();
        // SAFETY: このスレッドのメッセージを受けて配る。-1（失敗）と 0（WM_QUIT）で抜ける。
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            // SAFETY: 受けたメッセージを配る。
            unsafe { DispatchMessageW(&message) };
        }
        drop(APP.take());
    });
    // SAFETY: 自分のウィンドウを、作ったスレッドで壊す。
    let _ = unsafe { DestroyWindow(main) };
    result
}

/// `Engine`・表示・トレイ・入力スレッドを用意し、初期の `Effect` を実行する（構成 8 節の 3〜6）。
fn start(main: HWND) -> Result<App, Failure> {
    // 設定ファイルの読み込み（settings_file）は次の反復で足す。それまではファイルがないときと同じ既定値（APR-R-22）
    let (mut engine, mut effects) = Engine::new(settings_doc::load(None), clock::now());
    // 入力より前に、最初のイベントとして Windows の設定の値を渡す（構成 8 節の 4）
    effects.extend(engine.handle(system_event(), clock::now()));
    // 通せなくても常駐はできる（管理者として動くときに、普通の権限の 2 つ目の知らせが届かないだけ）
    let _ = instance::listen(main);
    let overlay = overlay::create().map_err(at("表示のウィンドウを作る"))?;
    let tray = tray::create(main, WM_APP_TRAY).map_err(at("タスクトレイにアイコンを出す"))?;
    // 押下の一覧は入力スレッドがないと頼めないので、初期の Effect はこの後に実行する（構成 8 節の 6）
    let input = input::start(main, WM_APP_INPUT).map_err(at("キーとマウスの入力を受け取る"))?;
    let mut app = App {
        main,
        engine,
        input,
        overlay,
        tray,
    };
    app.run_effects(effects);
    Ok(app)
}

fn system_event() -> Event {
    Event::System(SystemInfo {
        double_click: system::double_click(),
    })
}

/// 置き場の `App` に届いたか。
enum Access {
    /// 処理した（準備の前と片付けの後で `App` がないときは、何もせずにこれを返す）。
    Done,
    /// 使っている最中に呼び直された（`App` の処理の中で配られた）。後で処理し直す。
    Busy,
}

extern "system" fn procedure(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let access = match message {
        WM_APP_INPUT => with_app(App::on_input),
        WM_TIMER if wparam.0 == TIMER_ID => with_app(App::on_tick),
        // メッセージボックスはモーダルなループに入るので、`App` を借りずに出す（出ている間も入力と操作を処理する）
        WM_APP_SECOND_INSTANCE => {
            already_running::show();
            Access::Done
        }
        WM_APP_TRAY => match Notice::from_wparam(wparam) {
            Some(Notice::TogglePause) => with_app(App::toggle_pause),
            Some(Notice::SettingChange) => with_app(|app| app.handle_now(system_event())),
            // 確認も同じく、`App` を借りずに出す
            Some(Notice::Exit) => {
                if let Answer::Exit = exit_confirm::ask() {
                    // SAFETY: このスレッドのメッセージループに終わりを知らせる。
                    unsafe { PostQuitMessage(0) };
                }
                Access::Done
            }
            Some(Notice::EndSession) => end_session(),
            None => Access::Done,
        },
        // SAFETY: OS から受けた引数をそのまま既定の手続きに渡す。
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    };
    if let Access::Busy = access {
        // 落とすと、入力の起こし済みが立ったまま残って入力が止まり、片付けを飛ばすので、自分にポストし直す。
        // ポストしたメッセージは、使っている最中の処理が戻ってメッセージループに帰ってから配られる。
        // SAFETY: 受けた値をそのまま、自分のスレッドの自分のウィンドウへポストする。
        let _ = unsafe { PostMessageW(Some(hwnd), message, wparam, lparam) };
    }
    LRESULT(0)
}

/// 置き場の `App` を使う。
fn with_app(handle: impl FnOnce(&mut App)) -> Access {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut app) => {
            if let Some(app) = app.as_mut() {
                handle(app);
            }
            Access::Done
        }
        Err(_) => Access::Busy,
    })
}

/// サインアウト・シャットダウン：確認を出さずに、戻る前に入力・表示・トレイを片付ける（APP-R-16、APP-INV-8）。
/// `App` を使っている最中なら、その処理が戻った直後に片付ける（ポストし直す）。
fn end_session() -> Access {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut app) => {
            drop(app.take());
            // SAFETY: このスレッドのメッセージループに終わりを知らせる。
            unsafe { PostQuitMessage(0) };
            Access::Done
        }
        Err(_) => Access::Busy,
    })
}

impl App {
    /// キューが空になるまで取り出し、イベントの時刻で `Engine` に渡す（構成 7 節）。
    /// 取りこぼしていたら、空にした後で `InputLost` を渡す（ADR-0006 の 5）。
    fn on_input(&mut self) {
        let mut effects = Vec::new();
        for queued in self.input.drain() {
            effects.extend(self.engine.handle(queued.event, queued.at));
        }
        if self.input.take_lost() {
            effects.extend(self.engine.handle(Event::InputLost, clock::now()));
        }
        self.run_effects(effects);
    }

    fn on_tick(&mut self) {
        self.handle_now(Event::Tick);
    }

    /// トレイの「一時停止」。見た目とメニューのチェックを今の状態に合わせる（APP-R-5、APP-R-8、APP-INV-4）。
    fn toggle_pause(&mut self) {
        self.handle_now(Event::Ui(UiCommand::TogglePause));
        let look = if self.engine.is_paused() {
            Look::Paused
        } else {
            Look::Showing
        };
        self.tray.set_look(look);
    }

    /// 時刻を持たないイベントを今の時刻で渡す（構成 7 節）。
    fn handle_now(&mut self, event: Event) {
        let effects = self.engine.handle(event, clock::now());
        self.run_effects(effects);
    }

    /// `Effect` を実行し、要るときだけ描き直し、次の期限でタイマーを掛け直す（NFR-2）。
    fn run_effects(&mut self, effects: Vec<Effect>) {
        let redraw = effects
            .into_iter()
            .fold(false, |redraw, effect| match effect {
                Effect::Redraw => true,
                Effect::RequestPressedSnapshot => {
                    self.input.request_pressed_snapshot();
                    redraw
                }
                // 設定ウィンドウ・settings_file・知らせは次の反復で作る。それまでは開く操作も保存もないので届かない
                Effect::OpenSettings(_)
                | Effect::FocusSettings
                | Effect::CloseSettings
                | Effect::WriteSettings(_)
                | Effect::Notify(_) => redraw,
            });
        let now = clock::now();
        if redraw {
            // 長押しの秒数は Frame の文字に入っている（KEY-R-11）。期限ごとの Tick で描き直すだけでよい
            let frame = self.engine.frame(now);
            // 描けなかったときは古い表示を残さず隠す。次の入力やタイマーで描き直す
            if system::snapshot()
                .and_then(|monitors| self.overlay.draw(&frame, &monitors))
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

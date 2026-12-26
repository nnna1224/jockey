//! 束ねる上位：メッセージループ、キューの取り出し、`Engine` の呼び出し、`Effect` の実行、タイマー（構成 7・8 節）。

use std::cell::RefCell;
use std::collections::VecDeque;

use jockey_app::settings_doc::{self, Loaded, Settings, Warning};
use jockey_app::{
    Effect, Engine, Event, Millis, MonitorLayout, Notice, SaveFailed, SystemInfo, UiCommand,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, KillTimer, MSG,
    PostMessageW, PostQuitMessage, SetTimer, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_APP, WM_TIMER,
};

use crate::exit_confirm::{self, Answer};
use crate::failure::{Failure, at};
use crate::input::{self, InputGuard};
use crate::instance::{self, WM_APP_SECOND_INSTANCE};
use crate::overlay::{self, Overlay};
use crate::settings_window::{self, SettingsWindow};
use crate::tray::{self, Look, Tray};
use crate::{clock, settings_file, system, window};

/// 入力スレッドがキューに積んだことを知らせるメッセージ（ADR-0006 の 4）。
const WM_APP_INPUT: u32 = WM_APP + 1;
/// トレイからの知らせ（`WPARAM` が `tray::Notice`）。
const WM_APP_TRAY: u32 = WM_APP + 3;
/// 設定ウィンドウからの操作（`WPARAM` が `settings_window::Notice`）。
const WM_APP_SETTINGS: u32 = WM_APP + 4;
/// 設定ウィンドウが閉じているときの知らせ（`WPARAM` は `settings_window::notice_to_wparam`）。
const WM_APP_NOTICE: u32 = WM_APP + 5;
const TIMER_ID: usize = 1;

/// メインスレッドだけが持つ状態（ADR-0006 の 2）。落とす順（入力 → 表示 → トレイ → 設定ウィンドウ）で片付ける。
struct App {
    main: HWND,
    engine: Engine,
    input: InputGuard,
    overlay: Overlay,
    tray: Tray,
    settings: Option<SettingsWindow>,
    /// 接続中のモニタ。表示の変化の知らせで読み直す（構成 5.3 の `system`）。
    monitors: MonitorLayout,
    /// 閉じる操作で確定した値を保存している間だけ真。知らせは閉じた後に見えるメッセージボックスで出す（APR-R-20、APR-SC-84）。
    closing_settings: bool,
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
        // 設定ウィンドウのキーボードの操作（Tab・Enter・Esc など）は先に設定ウィンドウが処理する。
        while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
            if !settings_window::dialog_message(&message) {
                // SAFETY: 受けたメッセージを文字に直して配る（設定ウィンドウの欄の入力に要る）。
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
        drop(APP.take());
    });
    // SAFETY: 自分のウィンドウを、作ったスレッドで壊す。
    let _ = unsafe { DestroyWindow(main) };
    result
}

/// `Engine`・表示・トレイ・入力スレッドを用意し、初期の `Effect` を実行する（構成 8 節の 2〜6）。
fn start(main: HWND) -> Result<App, Failure> {
    let (mut engine, mut effects) = Engine::new(load_settings(), clock::now());
    // 入力より前に、最初のイベントとして Windows の設定の値を渡す（構成 8 節の 4）
    effects.extend(engine.handle(system_event(), clock::now()));
    let monitors = system::snapshot().map_err(at("モニタの一覧を読む"))?;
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
        settings: None,
        monitors,
        closing_settings: false,
    };
    app.run_effects(effects);
    Ok(app)
}

/// exe のフォルダの `jockey.ini` を読む（構成 8 節の 2）。ファイルがなければ既定値で、何も書かない（APR-R-22）。
/// あるのに読めなければ、全体が読めないとして既定値にして知らせる（APR-R-23）。
fn load_settings() -> Loaded {
    match settings_file::read() {
        Ok(file) => settings_doc::load(file.as_deref()),
        Err(_) => Loaded {
            settings: Settings::default(),
            warnings: vec![Warning::Broken],
        },
    }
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
        // 二重起動の知らせはトレイの「設定」と同じ入口（APP-R-4、ADR-0009）
        WM_APP_SECOND_INSTANCE => with_app(|app| app.ui(UiCommand::OpenSettings)),
        WM_APP_TRAY => match tray::Notice::from_wparam(wparam) {
            Some(tray::Notice::TogglePause) => with_app(|app| app.ui(UiCommand::TogglePause)),
            Some(tray::Notice::OpenSettings) => with_app(|app| app.ui(UiCommand::OpenSettings)),
            Some(tray::Notice::SettingChange) => with_app(|app| {
                app.handle_now(system_event());
                app.refresh_monitors();
            }),
            Some(tray::Notice::Exit) => ask_exit(),
            Some(tray::Notice::EndSession) => end_session(),
            None => Access::Done,
        },
        WM_APP_SETTINGS => match settings_window::Notice::from_wparam(wparam) {
            Some(settings_window::Notice::Exit) => ask_exit(),
            Some(notice) => with_app(|app| app.on_settings(notice)),
            None => Access::Done,
        },
        // メッセージボックスはモーダルなループに入るので、`App` を借りずに出す（出ている間も入力と操作を処理する）
        WM_APP_NOTICE => {
            if let Some(notice) = settings_window::notice_from_wparam(wparam) {
                settings_window::show_box(notice);
            }
            Access::Done
        }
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

/// トレイ・設定ウィンドウの「終了」：確認を出し、「終了」なら終わる（APP-R-11、APP-R-16）。確認はモーダルなループに
/// 入るので、`App` を借りずに出す。編集中の値は保存せずに捨てる（APR-R-27）。
fn ask_exit() -> Access {
    if let Answer::Exit = exit_confirm::ask() {
        // SAFETY: このスレッドのメッセージループに終わりを知らせる。
        unsafe { PostQuitMessage(0) };
    }
    Access::Done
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

    /// トレイ・設定ウィンドウ・二重起動の知らせからの操作。一時停止の見た目（トレイのアイコンとメニュー、
    /// 設定ウィンドウのチェック）を今の状態に合わせる（APP-R-5、APP-R-8、APP-INV-4）。
    fn ui(&mut self, command: UiCommand) {
        self.handle_now(Event::Ui(command));
        let paused = self.engine.is_paused();
        self.tray
            .set_look(if paused { Look::Paused } else { Look::Showing });
        if let Some(window) = &self.settings {
            window.set_paused(paused);
        }
    }

    /// 設定ウィンドウの操作（「終了」は `ask_exit`）。
    fn on_settings(&mut self, notice: settings_window::Notice) {
        use settings_window::Notice as N;
        let Some(window) = self.settings.as_mut() else {
            return;
        };
        match notice {
            // 値を変えたらすぐ効かせて保存する（APR-R-19、Q-APR-6）。文字サイズは確定したときだけ
            N::Edited | N::Commit | N::Close => {
                if notice != N::Edited {
                    window.commit();
                }
                if let Some(settings) = window.take_edit() {
                    self.closing_settings = notice == N::Close;
                    self.ui(UiCommand::EditSettings(settings));
                    self.closing_settings = false;
                }
                if notice == N::Close {
                    self.ui(UiCommand::CloseSettings);
                }
            }
            N::PauseChanged => {
                let paused = window.paused();
                self.ui(UiCommand::SetPaused(paused));
            }
            N::DpiChanged => {
                window.fit_dpi();
                self.refresh_monitors();
            }
            N::Exit => {}
        }
    }

    /// モニタの一覧を読み直し、表示と設定ウィンドウの選択肢を合わせる（APR-R-7、APR-R-8）。読めなければ前の一覧のまま。
    fn refresh_monitors(&mut self) {
        let Ok(monitors) = system::snapshot() else {
            return;
        };
        if monitors == self.monitors {
            return;
        }
        self.monitors = monitors;
        if let Some(window) = self.settings.as_mut() {
            window.set_monitors(&self.monitors);
        }
        self.run_effects(vec![Effect::Redraw]);
    }

    /// 時刻を持たないイベントを今の時刻で渡す（構成 7 節）。
    fn handle_now(&mut self, event: Event) {
        let effects = self.engine.handle(event, clock::now());
        self.run_effects(effects);
    }

    /// `Effect` を実行し、要るときだけ描き直し、次の期限でタイマーを掛け直す（NFR-2）。保存の結果は `SaveDone` で
    /// `Engine` に返し、それが返す `Effect` も続けて実行する。
    fn run_effects(&mut self, effects: Vec<Effect>) {
        let mut pending = VecDeque::from(effects);
        let mut redraw = false;
        while let Some(effect) = pending.pop_front() {
            match effect {
                Effect::Redraw => redraw = true,
                Effect::RequestPressedSnapshot => self.input.request_pressed_snapshot(),
                Effect::OpenSettings(settings) => pending.extend(self.open_settings(&settings)),
                Effect::FocusSettings => {
                    if let Some(window) = &self.settings {
                        window.focus();
                    }
                }
                Effect::CloseSettings => self.settings = None,
                Effect::WriteSettings(document) => {
                    let result = settings_file::write(&document).map_err(|_| SaveFailed);
                    pending.extend(self.engine.handle(Event::SaveDone(result), clock::now()));
                }
                Effect::Notify(notice) => self.notify(notice),
            }
        }
        let now = clock::now();
        if redraw {
            // 長押しの秒数は Frame の文字に入っている（KEY-R-11）。期限ごとの Tick で描き直すだけでよい
            let frame = self.engine.frame(now);
            // 描けなかったときは古い表示を残さず隠す。次の入力やタイマーで描き直す
            if self.overlay.draw(&frame, &self.monitors).is_err() {
                self.overlay.hide();
            }
        }
        self.schedule(now);
    }

    /// 設定ウィンドウを作る。作れなければ `Engine` の開いた状態を閉じて戻す（APP-INV-5 の状態を画面と合わせる）。
    fn open_settings(&mut self, settings: &Settings) -> Vec<Effect> {
        let paused = self.engine.is_paused();
        match settings_window::open(self.main, WM_APP_SETTINGS, settings, &self.monitors, paused) {
            Ok(window) => {
                self.settings = Some(window);
                Vec::new()
            }
            Err(_) => self
                .engine
                .handle(Event::Ui(UiCommand::CloseSettings), clock::now()),
        }
    }

    /// 設定ウィンドウが開いていればその中に、閉じていれば（閉じる操作の確定の保存中も）メッセージボックスで知らせる（構成 9 節、APP-R-17）。
    /// メッセージボックスはモーダルなループに入るので、`App` を借りていない所で出すようにポストする。
    fn notify(&self, notice: Notice) {
        match &self.settings {
            Some(window) if !self.closing_settings => window.show_status(notice),
            _ => {
                let wparam = settings_window::notice_to_wparam(notice);
                // SAFETY: 値だけのメッセージを自分のスレッドの自分のウィンドウへポストする。
                let _ = unsafe { PostMessageW(Some(self.main), WM_APP_NOTICE, wparam, LPARAM(0)) };
            }
        }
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

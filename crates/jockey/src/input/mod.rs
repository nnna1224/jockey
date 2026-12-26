//! 入力スレッド：Raw Input を受けて `Event` に変え、上限付きのキューでメインスレッドへ渡す（ADR-0004、ADR-0006）。

mod keys;
mod mouse;
mod thread;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::JoinHandle;

use jockey_app::{Event, Millis};
use windows::Win32::Foundation::{E_FAIL, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP, WM_CLOSE};
use windows::core::{Error, Result};

/// キューの容量（ADR-0006 の 3。暫定）。
const CAPACITY: usize = 1024;
/// メインスレッドからの「押下の一覧を作って」（入力スレッドのウィンドウへポストする）。
const WM_APP_SNAPSHOT: u32 = WM_APP + 1;

/// キューに積む 1 件。`at` はイベントの時刻（ADR-0006 の 8）。
pub(crate) struct Queued {
    pub(crate) event: Event,
    pub(crate) at: Millis,
}

/// 動いている入力スレッド。落とすと Raw Input の登録を外してスレッドを待つ（ADR-0006 の 11）。
pub(crate) struct InputGuard {
    window: Window,
    queue: Receiver<Queued>,
    signals: Arc<Signals>,
    thread: Option<JoinHandle<()>>,
}

/// 入力スレッドとメインスレッドが共有する合図（ADR-0006 の 4・5）。
///
/// 起こし損ねないことを言語の規則だけで保証するため、どちらの側も `woken` を `SeqCst` の `swap` で読み書きする。
/// 入力スレッドは「積む（または取りこぼしを立てる）→ `swap(true)`」、メインスレッドは「`swap(false)` → 取り出す」
/// の順にする。同じ変数への読み書きは一列に並ぶので、入力スレッドの `swap` が false を読めばそのスレッドが
/// ポストし、true を読めばメインスレッドの `swap(false)` がその後に来てその書き込みを読む。後者では入力スレッドの
/// 積んだもの・立てた取りこぼしが、その後の取り出しから必ず見える。
#[derive(Default)]
struct Signals {
    /// 起こし済み（ポストしてから、メインスレッドが取り出しを始めるまで）。
    woken: AtomicBool,
    /// 取りこぼした（キューがあふれた、または押下の一覧を頼めなかった）。
    lost: AtomicBool,
}

/// スレッドをまたいで渡すウィンドウ。`HWND` はポインタなので数として運ぶ。
#[derive(Clone, Copy)]
struct Window(usize);

impl Window {
    fn of(hwnd: HWND) -> Self {
        Self(hwnd.0 as usize)
    }

    fn hwnd(self) -> HWND {
        HWND(self.0 as *mut _)
    }

    fn post(self, message: u32) -> Result<()> {
        // SAFETY: 値だけのメッセージをポストする。ウィンドウが既に無ければ失敗が返るだけ。
        unsafe { PostMessageW(Some(self.hwnd()), message, WPARAM(0), LPARAM(0)) }
    }
}

/// 入力スレッドの出口：キューに積み、起こしていなければメインスレッドを起こす（ADR-0006 の 4）。
struct Outbox {
    queue: SyncSender<Queued>,
    signals: Arc<Signals>,
    main: Window,
    wake_message: u32,
    last_at: Millis,
}

impl Outbox {
    fn push(&mut self, event: Event, at: Millis) {
        // 時刻が逆戻りしないようにする（ADR-0006 の 8）
        let at = at.max(self.last_at);
        self.last_at = at;
        // あふれたら捨てて取りこぼしを立てる（ADR-0006 の 5）。どちらでも、起こしていなければ起こす
        if self.queue.try_send(Queued { event, at }).is_err() {
            self.signals.lost.store(true, Ordering::SeqCst);
        }
        if !self.signals.woken.swap(true, Ordering::SeqCst)
            && self.main.post(self.wake_message).is_err()
        {
            self.signals.woken.store(false, Ordering::SeqCst);
        }
    }
}

/// 入力スレッドを始める。`wake_message` を `main_window` にポストして、積んだことを知らせる。
pub(crate) fn start(main_window: HWND, wake_message: u32) -> Result<InputGuard> {
    let (queue_in, queue) = mpsc::sync_channel(CAPACITY);
    let signals = Arc::new(Signals::default());
    let outbox = Outbox {
        queue: queue_in,
        signals: Arc::clone(&signals),
        main: Window::of(main_window),
        wake_message,
        last_at: Millis::from_ms(0),
    };
    let (ready_in, ready) = mpsc::channel();
    let thread = std::thread::Builder::new()
        .name("input".into())
        .spawn(move || thread::run(outbox, ready_in))?;
    // 準備の結果を送らずにスレッドが終わったときだけ、受け取りに失敗する
    let window = ready
        .recv()
        .map_err(|_| Error::new(E_FAIL, "入力スレッドが準備の途中で終わりました"))??;
    Ok(InputGuard {
        window,
        queue,
        signals,
        thread: Some(thread),
    })
}

impl InputGuard {
    /// OS 上で押されているキーの一覧を、`Event::Pressed` として同じキューに積ませる（OV-R-7）。
    /// 頼めなければ取りこぼしを立て、次の取り出しの後で頼み直す（ADR-0006 の 5）。
    pub(crate) fn request_pressed_snapshot(&self) {
        if self.window.post(WM_APP_SNAPSHOT).is_err() {
            self.signals.lost.store(true, Ordering::SeqCst);
        }
    }

    /// 起こされたら、キューが空になるまで取り出す（ADR-0006 の 4）。
    pub(crate) fn drain(&self) -> impl Iterator<Item = Queued> + '_ {
        self.signals.woken.swap(false, Ordering::SeqCst);
        self.queue.try_iter()
    }

    /// 取りこぼしたかを読んで下ろす。キューを空にした後で呼ぶ（ADR-0006 の 5）。
    pub(crate) fn take_lost(&self) -> bool {
        self.signals.lost.swap(false, Ordering::SeqCst)
    }
}

impl Drop for InputGuard {
    fn drop(&mut self) {
        if self.window.post(WM_CLOSE).is_ok()
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
    }
}

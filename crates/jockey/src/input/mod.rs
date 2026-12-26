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
    woken: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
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

/// 入力スレッドの出口：キューに積み、空から積んだときだけメインスレッドを起こす（ADR-0006 の 4）。
struct Outbox {
    queue: SyncSender<Queued>,
    woken: Arc<AtomicBool>,
    main: Window,
    wake_message: u32,
    last_at: Millis,
}

impl Outbox {
    fn push(&mut self, event: Event, at: Millis) {
        // 時刻が逆戻りしないようにする（ADR-0006 の 8）
        let at = at.max(self.last_at);
        self.last_at = at;
        // あふれたら捨てる（反復 1 では取り直さない）。積めたら、起こしていなければ起こす
        let queued = self.queue.try_send(Queued { event, at }).is_ok();
        if queued
            && !self.woken.swap(true, Ordering::AcqRel)
            && self.main.post(self.wake_message).is_err()
        {
            self.woken.store(false, Ordering::Release);
        }
    }
}

/// 入力スレッドを始める。`wake_message` を `main_window` にポストして、積んだことを知らせる。
pub(crate) fn start(main_window: HWND, wake_message: u32) -> Result<InputGuard> {
    let (queue_in, queue) = mpsc::sync_channel(CAPACITY);
    let woken = Arc::new(AtomicBool::new(false));
    let outbox = Outbox {
        queue: queue_in,
        woken: Arc::clone(&woken),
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
        woken,
        thread: Some(thread),
    })
}

impl InputGuard {
    /// OS 上で押されているキーの一覧を、`Event::Pressed` として同じキューに積ませる（OV-R-7）。
    pub(crate) fn request_pressed_snapshot(&self) {
        // 失敗するのは入力スレッドが止まったときだけで、そのときは入力も届かない（ADR-0006 の未解決 4）
        let _ = self.window.post(WM_APP_SNAPSHOT);
    }

    /// 起こされたら、キューが空になるまで取り出す（ADR-0006 の 4）。
    pub(crate) fn drain(&self) -> impl Iterator<Item = Queued> + '_ {
        self.woken.store(false, Ordering::Release);
        self.queue.try_iter()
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

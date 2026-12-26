//! 時計を 1 つにする：システムの起動からの ms（ADR-0006 の 7・8）。

use jockey_app::Millis;
use windows::Win32::System::SystemInformation::{GetTickCount, GetTickCount64};

pub(crate) fn now() -> Millis {
    // SAFETY: 引数のない時刻の読み取り。
    Millis::from_ms(unsafe { GetTickCount64() })
}

/// メッセージの時刻（32 ビットの ms）を、`now` と同じ 64 ビットの時計に載せる（ADR-0006 の 8）。
pub(crate) fn from_message_time(message_time: u32) -> Millis {
    // SAFETY: 引数のない時刻の読み取り。
    let (now64, now32) = unsafe { (GetTickCount64(), GetTickCount()) };
    Millis::from_ms(now64.saturating_sub(u64::from(now32.wrapping_sub(message_time))))
}

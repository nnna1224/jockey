//! 二重起動の知らせ「JocKey はすでに起動しています」（APP-R-4 の暫定。反復 3 で設定ウィンドウを開く動きに置き換える）。
//!
//! 通知（バルーン・トースト）は Windows が記録を残すので使わず（NFR-4）、所有者のないメッセージボックスで出す。
//! メッセージボックスのループもウィンドウ宛てのメッセージを配るので、出ている間も入力・表示・トレイの操作は続く。
//! 呼び出し側は `App` を借りていない所で呼ぶ（出ている間に届くメッセージが `App` を使えるように）。

use std::cell::Cell;

use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MessageBoxW,
};
use windows::core::w;

thread_local! {
    /// 出ているか（同時に最大 1 つ。終了の確認と同じ）。
    static SHOWN: Cell<bool> = const { Cell::new(false) };
}

/// 出して閉じるまで待つ。すでに出ていれば新しく出さない。2 つ目から前面に出る権利を受けているので前面に出す（ADR-0009）。
pub(crate) fn show() {
    if SHOWN.replace(true) {
        return;
    }
    let style = MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND;
    // SAFETY: 所有するウィンドウなしで、静的な文字列でメッセージボックスを出し、閉じるまで待つ（その間もメッセージは配られる）。
    unsafe {
        MessageBoxW(
            None,
            w!("JocKey はすでに起動しています"),
            w!("JocKey"),
            style,
        )
    };
    SHOWN.set(false);
}

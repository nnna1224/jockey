//! `Effect::Notify` の知らせの文と、設定ウィンドウが閉じているときのメッセージボックス（構成 9 節、APP-R-17）。
//!
//! トースト・バルーン通知は Windows に記録を残させるので使わない（APP-R-17、Q-APP-11）。設定ウィンドウが開いていれば
//! その中の欄に出し、閉じていれば所有者のないメッセージボックスで出す。メッセージボックスのループもウィンドウ宛ての
//! メッセージを配るので、出ている間も入力・表示・トレイの操作は続く。呼ぶ側は `App` を借りていない所で呼ぶ。

use std::cell::Cell;

use jockey_app::Notice;
use windows::Win32::Foundation::WPARAM;
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW,
};
use windows::core::{HSTRING, w};

thread_local! {
    /// 出ているか（同時に最大 1 つ。終了の確認と同じ）。
    static SHOWN: Cell<bool> = const { Cell::new(false) };
}

const ALL: [Notice; 2] = [Notice::SettingsBroken, Notice::SaveFailed];

pub(super) fn text(notice: Notice) -> &'static str {
    match notice {
        Notice::SettingsBroken => {
            "設定ファイル jockey.ini を読めなかったため、既定の設定で動いています。ファイルは書き換えていません。"
        }
        Notice::SaveFailed => {
            "保存できませんでした。変更はまだ保存されていません（exe のフォルダに書き込めるか確かめてください）。"
        }
    }
}

/// メインのウィンドウへポストして、`App` を借りていない所で出すための値。
pub(crate) fn notice_to_wparam(notice: Notice) -> WPARAM {
    WPARAM(notice as usize + 1)
}

pub(crate) fn notice_from_wparam(wparam: WPARAM) -> Option<Notice> {
    ALL.into_iter()
        .find(|notice| notice_to_wparam(*notice) == wparam)
}

/// メッセージボックスで知らせて、閉じるまで待つ。すでに出ていれば新しく出さない。
pub(crate) fn show_box(notice: Notice) {
    if SHOWN.replace(true) {
        return;
    }
    let message = HSTRING::from(text(notice));
    // SAFETY: 所有するウィンドウなしで、生きている文字列でメッセージボックスを出し、閉じるまで待つ（その間もメッセージは配られる）。
    unsafe {
        MessageBoxW(
            None,
            &message,
            w!("JocKey"),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
        )
    };
    SHOWN.set(false);
}

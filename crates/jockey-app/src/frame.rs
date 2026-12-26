//! 描画モデル（構成 5.2）。R1 は縦に 1 項目 1 行で古い順に並べる（OV-R-9）。

use alloc::string::String;
use alloc::vec::Vec;
use jockey_domain::display::{DisplayList, Visible};
use jockey_domain::shared::{HoldSeconds, Millis, Span, hold_seconds, next_hold_change};

use crate::item::Item;

/// 長押しとみなして秒数を添え始めるまでの時間（OV-R-5。Q-6 の暫定で R1 の固定値）。
const HOLD_THRESHOLD: Span = Span::from_ms(500);

/// 描く項目の列（古い順）。表示停止中は空（OV-R-2）。
#[derive(Debug)]
pub struct Frame {
    pub items: Vec<ItemView>,
}

/// 1 項目の表記（長押しの秒数を含む）と不透明度（1.0〜0.0。OV-R-3, OV-R-4）。
#[derive(Debug)]
pub struct ItemView {
    pub text: String,
    pub opacity: f32,
}

pub(crate) fn build(list: &DisplayList<Item>, now: Millis) -> Frame {
    Frame {
        items: list
            .visible(now)
            .map(|visible| ItemView {
                text: visible.item.text(hold(&visible, now)),
                opacity: visible.opacity,
            })
            .collect(),
    }
}

/// 次に見た目が変わる時刻：表示列の時間（表示時間の終わり・フェード）と、押下中の項目の秒数の変わり目
/// （構成 7 節）。何も動かないときは `None`（NFR-2）。
pub(crate) fn next_deadline(list: &DisplayList<Item>, now: Millis) -> Option<Millis> {
    list.visible(now)
        .filter(|visible| visible.released_at.is_none())
        .filter_map(|visible| visible.item.hold_start())
        .map(|start| next_hold_change(start, now, HOLD_THRESHOLD))
        .chain(list.next_deadline(now))
        .min()
}

/// 押下中は今まで、離した後は離した時刻までの長押しの秒数（KEY-R-11）。
fn hold(visible: &Visible<'_, Item>, now: Millis) -> Option<HoldSeconds> {
    let start = visible.item.hold_start()?;
    hold_seconds(start, visible.released_at, now, HOLD_THRESHOLD)
}

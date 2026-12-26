//! 描画モデルと配置（構成 5.2）。R1 は縦に 1 項目 1 行で古い順に並べる（OV-R-9）。

use alloc::string::String;
use alloc::vec::Vec;
use jockey_domain::appearance::{
    Anchor, AppearanceSettings, MonitorLayout, Rect, Size, Target, TextSize, arrange,
    resolve_placement,
};
use jockey_domain::display::{DisplayList, Visible};
use jockey_domain::shared::{HoldSeconds, Millis, hold_seconds, next_hold_change};

use crate::item::{HOLD_THRESHOLD, Item};

/// 描く項目の列（古い順）と、いま効いている見た目と位置。表示停止中は `items` が空（OV-R-2）。
#[derive(Debug)]
pub struct Frame {
    pub items: Vec<ItemView>,
    appearance: AppearanceSettings,
}

/// 1 項目の表記（長押しの秒数を含む）と不透明度（1.0〜0.0。OV-R-3, OV-R-4）。
#[derive(Debug)]
pub struct ItemView {
    pub text: String,
    pub opacity: f32,
}

/// 隅からの距離（DIP。R1 は既定値で固定。表示先の DPI だけで拡大する。APR-R-3、APR-R-8）。
const OFFSET_DIP: u32 = 24;
/// 文字サイズが既定（24 pt）のときの項目の余白・角丸・項目の間隔（DIP）。文字サイズと同じ比率で変える（APR-R-12）。
const PADDING_X_DIP: u32 = 12;
const PADDING_Y_DIP: u32 = 6;
const RADIUS_DIP: u32 = 8;
const GAP_DIP: u32 = 8;
const BASE_DPI: u64 = 96;
const POINTS_PER_INCH: f32 = 72.0;

pub(crate) fn build(
    list: &DisplayList<Item>,
    now: Millis,
    appearance: &AppearanceSettings,
) -> Frame {
    Frame {
        items: list
            .visible(now)
            .map(|visible| ItemView {
                text: visible.item.text(hold(&visible, now)),
                opacity: visible.opacity,
            })
            .collect(),
        appearance: appearance.clone(),
    }
}

impl Frame {
    /// 描く先：指定のモニタ、なければ主モニタ（APR-R-6、APR-R-7）と、その DPI での大きさ（APR-R-8）。
    pub fn screen<'a>(&self, monitors: &'a MonitorLayout) -> Screen<'a> {
        Screen {
            target: monitors.target(&self.appearance.monitor),
            anchor: self.appearance.anchor,
            text_size: self.appearance.text_size,
        }
    }
}

/// 表示先のモニタに描くときの大きさと配置。`Shell` はこれで文字を測り、`place` で位置を得る。
#[derive(Debug)]
pub struct Screen<'a> {
    target: Target<'a>,
    anchor: Anchor,
    text_size: TextSize,
}

/// `Screen::place` の結果：オーバーレイの窓の画面上の矩形と、描く項目（古い順）。
#[derive(Debug, PartialEq, Eq)]
pub struct Placed {
    pub window: Rect,
    pub items: Vec<PlacedItem>,
}

/// 描く 1 項目。矩形は窓の左上が原点。`area` は背景の角丸を描く範囲、`text` は文字を描く範囲。
#[derive(Debug, PartialEq, Eq)]
pub struct PlacedItem {
    /// `Frame::items` の位置。収まらない古い項目は描かないので、先頭が飛ぶことがある。
    pub index: usize,
    pub area: Rect,
    pub text: Rect,
}

impl Screen<'_> {
    /// DirectWrite に渡す文字の大きさ（物理ピクセル。ポイント × DPI ÷ 72。APR-R-8）。
    pub fn font_size(&self) -> f32 {
        self.text_size.pt() as f32 * self.target.monitor.dpi.get() as f32 / POINTS_PER_INCH
    }

    /// 背景の角丸の半径（物理ピクセル）。
    pub fn corner_radius(&self) -> u32 {
        self.by_text(RADIUS_DIP)
    }

    /// 測った各項目の文字の大きさ（物理ピクセル。Shell が切り上げて渡す。`Frame::items` と同じ順）から、
    /// 窓と各項目の位置を決める（APR-R-3〜APR-R-5、APR-R-17、APR-INV-3）。
    pub fn place(&self, text_sizes: &[Size]) -> Placed {
        let (pad_x, pad_y) = (self.by_text(PADDING_X_DIP), self.by_text(PADDING_Y_DIP));
        let boxes: Vec<Size> = text_sizes
            .iter()
            .map(|text| Size {
                width: text.width.saturating_add(2 * pad_x),
                height: text.height.saturating_add(2 * pad_y),
            })
            .collect();
        let work_area = self.target.monitor.work_area;
        let arranged = arrange(
            self.anchor,
            &boxes,
            self.by_text(GAP_DIP),
            work_area.size.height,
        );
        let window = resolve_placement(
            self.anchor,
            self.by_dpi(OFFSET_DIP),
            work_area,
            arranged.size,
        );
        let items = arranged
            .boxes
            .into_iter()
            .zip(text_sizes[arranged.skipped..].iter())
            .enumerate()
            .map(|(drawn, (area, text))| PlacedItem {
                index: arranged.skipped + drawn,
                area,
                text: Rect {
                    x: area.x.saturating_add_unsigned(pad_x),
                    y: area.y.saturating_add_unsigned(pad_y),
                    size: *text,
                },
            })
            .collect();
        Placed { window, items }
    }

    /// DIP を表示先の DPI で物理ピクセルにする（四捨五入）。
    fn by_dpi(&self, dip: u32) -> u32 {
        let dpi = u64::from(self.target.monitor.dpi.get());
        to_u32((u64::from(dip) * dpi + BASE_DPI / 2) / BASE_DPI)
    }

    /// 既定の文字サイズでの DIP を、文字サイズの比率と DPI で物理ピクセルにする（四捨五入。APR-R-12）。
    fn by_text(&self, dip: u32) -> u32 {
        let base = BASE_DPI * u64::from(TextSize::default().pt());
        let scaled = u64::from(dip)
            * u64::from(self.text_size.pt())
            * u64::from(self.target.monitor.dpi.get());
        to_u32((scaled + base / 2) / base)
    }
}

fn to_u32(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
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

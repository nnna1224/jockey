//! 描画モデル（構成 5.2）。R1 は縦に 1 項目 1 行で古い順に並べる（OV-R-9）。

use alloc::string::String;
use alloc::vec::Vec;
use jockey_domain::display::DisplayList;
use jockey_domain::shared::Millis;

use crate::item::Item;

/// 描く項目の列（古い順）。
#[derive(Debug)]
pub struct Frame {
    pub items: Vec<ItemView>,
}

/// 1 項目の表記と不透明度（1.0〜0.0。OV-R-3, OV-R-4）。
#[derive(Debug)]
pub struct ItemView {
    pub text: String,
    pub opacity: f32,
}

pub(crate) fn build(list: &DisplayList<Item>, now: Millis) -> Frame {
    Frame {
        items: list
            .visible(now)
            .map(|(item, opacity)| ItemView {
                text: item.text(),
                opacity,
            })
            .collect(),
    }
}

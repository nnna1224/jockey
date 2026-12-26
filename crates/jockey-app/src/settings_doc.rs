//! 設定ファイル `jockey.ini` の文書 ⇔ `Settings`（ADR-0008）。純粋な文字列の変換で、読み書きは Shell の `settings_file`。
//!
//! R1 の文書（項目の名前と値の書き方。ADR-0008 の「工程 3 で決める」の答え）。節は `[appearance]` で、項目は
//! - `monitor`：`primary`（主モニタ）か、モニタを識別する値（`MonitorId`）
//! - `anchor`：`top-left`・`top-right`・`bottom-left`・`bottom-right`
//! - `text_size`：8〜96 の整数（pt）
//!
//! 値は `=` の後ろの行末までなので、行の途中の `;` は注釈ではなく値の一部になる。

use alloc::string::String;
use alloc::vec::Vec;
use jockey_domain::appearance::{Anchor, AppearanceSettings, MonitorId, MonitorRef, TextSize};

/// 設定ファイルに書く値のすべて（APR-R-26、APR-INV-7）。入力内容・一時停止の状態は持たない（APP-R-2）。
/// R2 で F5 の `GroupingSetting`、R3 で F6 の `PrivacySettings` を足す。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub appearance: AppearanceSettings,
}

/// 読み込みの結果。`settings` は常に全項目がそろった有効な値（APR-INV-2）。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loaded {
    pub settings: Settings,
    pub warnings: Vec<Warning>,
}

/// 読み込みで既定値に戻したこと。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// 全体が読めない（UTF-8 でない、または 4 種類のどれでもない行がある）ので全項目を既定値にした（APR-R-23）。
    Broken,
    /// 値が範囲外・型違いなので、その項目だけ既定値にした（APR-R-24）。
    Invalid(Field),
}

/// 設定ファイルの項目。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Monitor,
    Anchor,
    TextSize,
}

const APPEARANCE: &str = "appearance";
const PRIMARY: &str = "primary";
const ANCHORS: [Anchor; 4] = [
    Anchor::TopLeft,
    Anchor::TopRight,
    Anchor::BottomLeft,
    Anchor::BottomRight,
];

/// 起動時に読んだファイルの中身から `Settings` を作る。ファイルがない（`None`）なら既定値（APR-R-22）。
/// 欠けた項目は知らせずに既定値（APR-R-24、APR-R-31）、知らない節・項目は無視し、同じ項目は後の値を使う（ADR-0008）。
pub fn load(file: Option<&[u8]>) -> Loaded {
    let Some(bytes) = file else {
        return Loaded::default();
    };
    let Some(items) = core::str::from_utf8(bytes)
        .ok()
        .and_then(|text| items(text.strip_prefix('\u{feff}').unwrap_or(text)))
    else {
        return Loaded {
            settings: Settings::default(),
            warnings: alloc::vec![Warning::Broken],
        };
    };
    let mut warnings = Vec::new();
    let appearance = AppearanceSettings {
        monitor: read(&items, &mut warnings, Field::Monitor, monitor),
        anchor: read(&items, &mut warnings, Field::Anchor, anchor),
        text_size: read(&items, &mut warnings, Field::TextSize, |value| {
            TextSize::new(value.parse().ok()?)
        }),
    };
    Loaded {
        settings: Settings { appearance },
        warnings,
    }
}

/// `[appearance]` の項目の最後の値を読む。なければ既定値、読めなければ既定値にして警告を足す（APR-R-24）。
fn read<T: Default>(
    items: &[(&str, &str, &str)],
    warnings: &mut Vec<Warning>,
    field: Field,
    parse: impl Fn(&str) -> Option<T>,
) -> T {
    let key = match field {
        Field::Monitor => "monitor",
        Field::Anchor => "anchor",
        Field::TextSize => "text_size",
    };
    let Some((_, _, value)) = items
        .iter()
        .rev()
        .find(|(section, name, _)| *section == APPEARANCE && *name == key)
    else {
        return T::default();
    };
    parse(value).unwrap_or_else(|| {
        warnings.push(Warning::Invalid(field));
        T::default()
    })
}

/// 保存する文書。改行は CRLF、BOM と注釈は書かない（ADR-0008）。
pub(crate) fn serialize(settings: &Settings) -> String {
    let appearance = &settings.appearance;
    let monitor = match &appearance.monitor {
        MonitorRef::Primary => PRIMARY,
        MonitorRef::Monitor(id) => id.as_str(),
    };
    let anchor = anchor_name(appearance.anchor);
    alloc::format!(
        "[{APPEARANCE}]\r\nmonitor = {monitor}\r\nanchor = {anchor}\r\ntext_size = {}\r\n",
        appearance.text_size.pt()
    )
}

/// 行を（節, 名前, 値）の列にする。4 種類（空行・注釈・節・項目）のどれでもない行があれば `None`（APR-R-23）。
fn items(text: &str) -> Option<Vec<(&str, &str, &str)>> {
    let mut section = "";
    let mut items = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = name.trim();
        } else {
            let (name, value) = line.split_once('=')?;
            items.push((section, name.trim(), value.trim()));
        }
    }
    Some(items)
}

/// 「primary」なら主モニタ、それ以外はモニタを識別する値（Windows の識別子が「primary」になることはない）。
fn monitor(value: &str) -> Option<MonitorRef> {
    if value == PRIMARY {
        return Some(MonitorRef::Primary);
    }
    MonitorId::new(value).map(MonitorRef::Monitor)
}

fn anchor(value: &str) -> Option<Anchor> {
    ANCHORS
        .into_iter()
        .find(|anchor| anchor_name(*anchor) == value)
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::TopLeft => "top-left",
        Anchor::TopRight => "top-right",
        Anchor::BottomLeft => "bottom-left",
        Anchor::BottomRight => "bottom-right",
    }
}

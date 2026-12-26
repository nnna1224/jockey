//! F4 見た目と位置（appearance.md）。R1 で設定できる表示先のモニタ・基準の隅・文字サイズと、
//! 表示先の決め方・配置の整数（物理ピクセル）の計算。

use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU32;

/// 基準の隅（S-APR-1）。既定は右下。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl Anchor {
    fn is_left(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::BottomLeft)
    }

    fn is_top(self) -> bool {
        matches!(self, Anchor::TopLeft | Anchor::TopRight)
    }
}

/// 文字サイズ（ポイント）。範囲外の値は作れない（APR-INV-1）。既定は 24 pt（Q-APR-1 の仮の案）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextSize(u32);

impl TextSize {
    pub const MIN: u32 = 8;
    pub const MAX: u32 = 96;

    /// 範囲内なら作る。設定ファイルの値の検証に使う（APR-R-24）。
    pub fn new(pt: u32) -> Option<Self> {
        (Self::MIN..=Self::MAX).contains(&pt).then_some(Self(pt))
    }

    /// 設定ウィンドウの数値欄の入力：整数なら範囲の端で止め（APR-R-1）、空欄・整数でない入力は直前の値に戻す（APR-R-2）。
    pub fn from_input(text: &str, previous: Self) -> Self {
        text.trim().parse::<i64>().map_or(previous, |pt| {
            Self(pt.clamp(i64::from(Self::MIN), i64::from(Self::MAX)) as u32)
        })
    }

    pub fn pt(self) -> u32 {
        self.0
    }
}

impl Default for TextSize {
    fn default() -> Self {
        Self(24)
    }
}

/// 設定ファイルで主モニタの指定を表す値（大小文字を区別する。ADR-0008）。`MonitorId` はこの値にならない。
pub const PRIMARY_VALUE: &str = "primary";

/// モニタを識別する値（Shell が OS から読む）。空でなく、前後に空白がなく、制御文字を含まず、
/// `PRIMARY_VALUE` でない（設定ファイルの 1 行の値として、そのまま同じモニタの指定に読み戻せる。ADR-0008）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorId(String);

impl MonitorId {
    pub fn new(id: &str) -> Option<Self> {
        let valid = !id.is_empty()
            && id.trim() == id
            && !id.chars().any(char::is_control)
            && id != PRIMARY_VALUE;
        valid.then(|| Self(id.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 表示先のモニタの指定（S-APR-1）。既定は主モニタ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum MonitorRef {
    #[default]
    Primary,
    Monitor(MonitorId),
}

/// R1 で設定できる見た目と位置の組（APR-INV-1、APR-INV-2）。どの値も検証済みの型なので、どの組み合わせも有効。
/// 既定値は「値の範囲と既定値」の表のとおり（APR-R-21 の `reset_to_default`）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppearanceSettings {
    pub monitor: MonitorRef,
    pub anchor: Anchor,
    pub text_size: TextSize,
}

/// 物理ピクセルの大きさ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// 物理ピクセルの矩形。幅・高さを符号なしで持つので、裏返った矩形は作れない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub size: Size,
}

impl Rect {
    /// 左・上・右・下の座標から作る。右が左より小さい（下が上より小さい）ときは幅（高さ）0。
    pub fn from_edges(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        let length =
            |start: i32, end: i32| u32::try_from(i64::from(end) - i64::from(start)).unwrap_or(0);
        Self {
            x: left,
            y: top,
            size: Size {
                width: length(left, right),
                height: length(top, bottom),
            },
        }
    }

    pub fn right(&self) -> i32 {
        self.x.saturating_add_unsigned(self.size.width)
    }

    pub fn bottom(&self) -> i32 {
        self.y.saturating_add_unsigned(self.size.height)
    }
}

/// 接続中のモニタの 1 つ：作業領域（タスクバーを除く。Q-APR-3 の暫定）と DPI（APR-R-8）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub id: MonitorId,
    pub work_area: Rect,
    pub dpi: NonZeroU32,
}

/// 接続中のモニタの一覧（仕様書の `MonitorLayout`）。主モニタは常に 1 つある。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorLayout {
    primary: Monitor,
    others: Vec<Monitor>,
}

/// 表示するモニタ。`substituted` は、指定のモニタが見つからず主モニタで代わりに表示するとき `true`（APR-R-6）。
#[derive(Clone, Copy, Debug)]
pub struct Target<'a> {
    pub monitor: &'a Monitor,
    pub substituted: bool,
}

impl MonitorLayout {
    pub fn new(primary: Monitor, others: Vec<Monitor>) -> Self {
        Self { primary, others }
    }

    /// 主モニタを先頭に、接続中のモニタ（設定ウィンドウの選択肢）。
    pub fn monitors(&self) -> impl Iterator<Item = &Monitor> {
        core::iter::once(&self.primary).chain(&self.others)
    }

    /// 指定のモニタが接続されていればそれを、なければ主モニタを返す（APR-R-6、APR-R-7）。指定は変えない。
    pub fn target(&self, monitor: &MonitorRef) -> Target<'_> {
        let found = match monitor {
            MonitorRef::Primary => Some(&self.primary),
            MonitorRef::Monitor(id) => self.monitors().find(|candidate| candidate.id == *id),
        };
        Target {
            monitor: found.unwrap_or(&self.primary),
            substituted: found.is_none(),
        }
    }
}

/// `arrange` の結果：オーバーレイの大きさと、描く項目の矩形（オーバーレイの左上が原点）。
/// 矩形は `sizes[skipped..]` と同じ順。
#[derive(Debug, PartialEq, Eq)]
pub struct Arranged {
    pub size: Size,
    pub boxes: Vec<Rect>,
    pub skipped: usize,
}

/// 縦（R1。OV-R-9）：項目を古い順に上から下へ `gap` を空けて積み、左右は基準の隅の側に揃える（APR-R-4、APR-R-17）。
/// 新しい項目から順に積み、幅か高さが `bound` に収まらない項目に当たったら、その項目とそれより古い項目を
/// 描かない。最も新しい項目は必ず描き、それだけで `bound` に収まらないときはその 1 項目だけを描く
/// （APR-R-35、APR-INV-3。Q-APR-19 で決定）。
pub fn arrange(anchor: Anchor, sizes: &[Size], gap: u32, bound: Size) -> Arranged {
    let (mut height, mut all_fit) = (0u64, true);
    let shown = sizes
        .iter()
        .rev()
        .enumerate()
        .take_while(|&(newer, size)| {
            let next =
                height + u64::from(size.height) + if newer == 0 { 0 } else { u64::from(gap) };
            all_fit &= size.width <= bound.width && next <= u64::from(bound.height);
            let drawn = newer == 0 || all_fit;
            if drawn {
                height = next;
            }
            drawn
        })
        .count();
    let skipped = sizes.len() - shown;
    let drawn = &sizes[skipped..];
    let width = drawn.iter().map(|size| size.width).max().unwrap_or(0);
    let mut top = 0i32;
    let boxes = drawn
        .iter()
        .map(|size| {
            let x = if anchor.is_left() {
                0
            } else {
                (width - size.width) as i32
            };
            let rect = Rect {
                x,
                y: top,
                size: *size,
            };
            top = rect.bottom().saturating_add_unsigned(gap);
            rect
        })
        .collect();
    Arranged {
        size: Size {
            width,
            height: u32::try_from(height).unwrap_or(u32::MAX),
        },
        boxes,
        skipped,
    }
}

/// オーバーレイを作業領域の基準の隅から `offset` だけ内側に置き（APR-R-3）、はみ出すなら内側へ寄せる
/// （APR-R-5、APR-INV-3）。作業領域より大きい向きは、左端・上端を作業領域に揃える。
pub fn resolve_placement(anchor: Anchor, offset: u32, work_area: Rect, size: Size) -> Rect {
    let place = |start: i32, length: u32, len: u32, from_start: bool| -> i32 {
        let (start, end) = (i64::from(start), i64::from(start) + i64::from(length));
        let (offset, len) = (i64::from(offset), i64::from(len));
        let wanted = if from_start {
            start + offset
        } else {
            end - offset - len
        };
        wanted.min(end - len).max(start) as i32
    };
    Rect {
        x: place(
            work_area.x,
            work_area.size.width,
            size.width,
            anchor.is_left(),
        ),
        y: place(
            work_area.y,
            work_area.size.height,
            size.height,
            anchor.is_top(),
        ),
        size,
    }
}

//! 項目の配置：作業領域の右下に、古い順に上から下へ縦に積む純粋な計算（OV-R-9、構成 5.2 の `place` の R1 版）。

/// 物理ピクセルの矩形。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) right: f32,
    pub(super) bottom: f32,
}

/// ウィンドウの位置と大きさ、ウィンドウの中での各項目の矩形（項目と同じ順）。
#[derive(Debug, PartialEq)]
pub(super) struct Placed {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) boxes: Vec<Rect>,
}

/// `sizes` は各項目の（幅, 高さ）。項目は右揃えで、`gap` を空けて縦に並べる。
/// 全体は作業領域の右下から `margin` だけ離す。
pub(super) fn place(
    work_right: i32,
    work_bottom: i32,
    sizes: &[(f32, f32)],
    margin: f32,
    gap: f32,
) -> Placed {
    let width = sizes.iter().map(|&(w, _)| w).fold(0.0, f32::max).ceil();
    let boxes: Vec<Rect> = sizes
        .iter()
        .scan(0.0, |top: &mut f32, &(w, h)| {
            let rect = Rect {
                left: width - w,
                top: *top,
                right: width,
                bottom: *top + h,
            };
            *top += h + gap;
            Some(rect)
        })
        .collect();
    let height = boxes.last().map_or(0.0, |last| last.bottom).ceil();
    Placed {
        x: work_right - margin.round() as i32 - width as i32,
        y: work_bottom - margin.round() as i32 - height as i32,
        width: width as i32,
        height: height as i32,
        boxes,
    }
}

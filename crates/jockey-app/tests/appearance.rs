//! F4 見た目と位置のシナリオのうち R1 の部分（appearance.md の S-APR-1・S-APR-3・S-APR-7・S-APR-9・S-APR-11 の縦）と、
//! 設定ファイルの文書（ADR-0008）。設定ウィンドウ・ファイルの読み書き・描画そのものは Shell の担当。

mod common;

use core::num::NonZeroU32;

use common::*;
use jockey_app::settings_doc::{self, Field, Loaded, Settings, Warning};
use jockey_app::{
    Anchor, AppearanceSettings, Effect, Monitor, MonitorId, MonitorLayout, MonitorRef, Notice,
    Placed, Rect, Size, TextSize,
};

const EXTERNAL: &str = r"\\.\DISPLAY2";

fn monitor(id: &str, x: i32, width: u32, height: u32, dpi: u32) -> Monitor {
    Monitor {
        id: MonitorId::new(id).unwrap(),
        work_area: Rect {
            x,
            y: 0,
            size: Size { width, height },
        },
        dpi: NonZeroU32::new(dpi).unwrap(),
    }
}

/// 主モニタ（作業領域 1920×1040、拡大率 100%）だけ。
fn primary_only() -> MonitorLayout {
    MonitorLayout::new(monitor(r"\\.\DISPLAY1", 0, 1920, 1040, 96), vec![])
}

/// 主モニタと、右に並んだ外部モニタ（作業領域 2560×1400、拡大率 150%）。
fn with_external() -> MonitorLayout {
    MonitorLayout::new(
        monitor(r"\\.\DISPLAY1", 0, 1920, 1040, 96),
        vec![monitor(EXTERNAL, 1920, 2560, 1400, 144)],
    )
}

fn settings(monitor: MonitorRef, anchor: Anchor, text_size: u32) -> Settings {
    Settings {
        appearance: AppearanceSettings {
            monitor,
            anchor,
            text_size: TextSize::new(text_size).unwrap(),
        },
    }
}

fn external() -> MonitorRef {
    MonitorRef::Monitor(MonitorId::new(EXTERNAL).unwrap())
}

fn text(width: u32, height: u32) -> Size {
    Size { width, height }
}

/// いま効いている設定で、`n` 項目（文字の大きさはどれも 100×40）を配置する。
fn place_items(run: Run, n: u32, monitors: &MonitorLayout) -> Placed {
    let run = run.fill(n);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    frame
        .screen(monitors)
        .place(&vec![text(100, 40); n as usize])
}

/// いま効いている設定（`Engine` の外からは、設定ウィンドウを開き直したときの初めの値で見る）。
fn effective(run: Run) -> Settings {
    let run = run.close_settings().open_settings();
    match &run.effects[..] {
        [Effect::OpenSettings(settings)] => settings.clone(),
        other => panic!("{other:?}"),
    }
}

fn load(text: &str) -> Loaded {
    settings_doc::load(Some(text.as_bytes()))
}

// ---- S-APR-3 文字サイズ（値の範囲） ----

// APR-SC-1（APR-R-1）：範囲外の値は端で止まる
#[test]
fn apr_sc_1_text_size_above_range_stops_at_max() {
    let previous = TextSize::default();
    assert_eq!(TextSize::from_input("200", previous).pt(), 96);
    assert_eq!(TextSize::from_input("0", previous).pt(), 8);
    assert_eq!(TextSize::from_input("-5", previous).pt(), 8);
}

// APR-SC-2（APR-R-1）：下限・上限ちょうどは受け付ける
#[test]
fn apr_sc_2_text_size_at_bounds_is_accepted() {
    let previous = TextSize::default();
    assert_eq!(TextSize::from_input("8", previous).pt(), 8);
    assert_eq!(TextSize::from_input(" 96 ", previous).pt(), 96);
}

// APR-R-2：数値でない入力は直前の値に戻す（APR-SC-3 の文字サイズ版）
#[test]
fn apr_r_2_non_numeric_text_size_keeps_previous() {
    let previous = TextSize::new(48).unwrap();
    for input in ["", "  ", "abc", "24.5", "２４"] {
        assert_eq!(TextSize::from_input(input, previous), previous, "{input:?}");
    }
}

// APR-INV-1：範囲外の文字サイズは作れない
#[test]
fn apr_inv_1_text_size_out_of_range_cannot_be_made() {
    assert_eq!(TextSize::new(7), None);
    assert_eq!(TextSize::new(97), None);
    assert_eq!(TextSize::new(8).map(TextSize::pt), Some(8));
}

// ---- S-APR-1 表示するモニタと画面の隅 ----

// APR-SC-4（APR-R-3）：右下・距離 24・作業領域 1920×1040 → 右下の角が (1896, 1016)
#[test]
fn apr_sc_4_bottom_right_corner_is_offset_from_work_area() {
    let placed = place_items(Run::started(), 1, &primary_only());
    assert_eq!(placed.window.right(), 1896);
    assert_eq!(placed.window.bottom(), 1016);
}

// APR-SC-5（APR-R-4）：右下が基準・縦で項目が増えても、右下の角は動かず上へ広がる
#[test]
fn apr_sc_5_overlay_grows_away_from_anchor() {
    let one = place_items(Run::started(), 1, &primary_only());
    let three = place_items(Run::started(), 3, &primary_only());
    assert_eq!(
        (three.window.right(), three.window.bottom()),
        (one.window.right(), one.window.bottom())
    );
    assert!(three.window.y < one.window.y);
}

// APR-SC-6（APR-R-5、APR-INV-3）：作業領域からはみ出すときは内側へ寄せる
#[test]
fn apr_sc_6_overlay_is_pushed_inside_work_area() {
    let run = Run::started().fill(1);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let placed = frame.screen(&primary_only()).place(&[text(1880, 40)]); // 枠の幅 1904。隅から 24 では左へ 8 はみ出す
    assert_eq!(placed.window.x, 0, "左端が作業領域の左端に揃う");
    assert!(placed.window.right() <= 1920);
}

// APR-SC-7（APR-R-6）：選んだモニタがなければ主モニタに表示し、保存された表示先は変えない
#[test]
fn apr_sc_7_missing_monitor_falls_back_to_primary() {
    let file = format!("[appearance]\r\nmonitor = {EXTERNAL}\r\n");
    let run = Run::launched_with(Some(&file)).snapshot([]);
    assert!(
        primary_only().target(&external()).substituted,
        "設定ウィンドウに代わりに主モニタを使っていると出す"
    );
    let placed = place_items(run, 1, &primary_only());
    assert_eq!(placed.window.right(), 1896);
    let run = Run::launched_with(Some(&file));
    assert_eq!(effective(run).appearance.monitor, external());
}

// APR-SC-8・APR-SC-9（APR-R-7）：表示先のモニタが外れたら主モニタへ、戻ったら元のモニタへ
#[test]
fn apr_sc_8_9_follow_monitor_detach_and_return() {
    let file = format!("[appearance]\nmonitor = {EXTERNAL}\n");
    let run = || Run::launched_with(Some(&file)).snapshot([]);
    let on_external = place_items(run(), 1, &with_external());
    assert!(on_external.window.x >= 1920);
    let detached = place_items(run(), 1, &primary_only());
    assert!(detached.window.right() <= 1920);
    let returned = place_items(run(), 1, &with_external());
    assert_eq!(returned, on_external);
}

// APR-SC-10（APR-R-8）：文字 24 pt・距離 24 は、100% で 32 px・24 px、150% で 48 px・36 px
#[test]
fn apr_sc_10_sizes_follow_monitor_dpi() {
    let run = Run::started();
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let normal = MonitorLayout::new(monitor("A", 0, 1920, 1040, 96), vec![]);
    let large = MonitorLayout::new(monitor("A", 0, 1920, 1040, 144), vec![]);
    assert_eq!(frame.screen(&normal).font_size(), 32.0);
    assert_eq!(frame.screen(&large).font_size(), 48.0);
    let run = run.fill(1);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let corner = |monitors: &MonitorLayout| {
        let window = frame.screen(monitors).place(&[text(100, 40)]).window;
        (1920 - window.right(), 1040 - window.bottom())
    };
    assert_eq!(corner(&normal), (24, 24));
    assert_eq!(corner(&large), (36, 36));
}

// APR-SC-11（APR-R-3）：解像度を下げても、新しい作業領域の右下から距離 24
#[test]
fn apr_sc_11_resolution_change_keeps_offset() {
    let small = MonitorLayout::new(monitor("A", 0, 1280, 680, 96), vec![]);
    let placed = place_items(Run::started(), 1, &small);
    assert_eq!((placed.window.right(), placed.window.bottom()), (1256, 656));
}

// APR-R-3、APR-R-17：隅ごとに角の位置が決まり、縦では古い項目が上、新しい項目が下
#[test]
fn apr_r_3_each_anchor_places_its_corner() {
    let cases = [
        (Anchor::TopLeft, (24, 24)),
        (Anchor::TopRight, (1896, 24)),
        (Anchor::BottomLeft, (24, 1016)),
        (Anchor::BottomRight, (1896, 1016)),
    ];
    for (anchor, corner) in cases {
        let file = format!("[appearance]\nanchor = {}\n", anchor_name(anchor));
        let placed = place_items(
            Run::launched_with(Some(&file)).snapshot([]),
            2,
            &primary_only(),
        );
        let window = placed.window;
        let x = if corner.0 == 24 {
            window.x
        } else {
            window.right()
        };
        let y = if corner.1 == 24 {
            window.y
        } else {
            window.bottom()
        };
        assert_eq!((x, y), corner, "{anchor:?}");
        assert!(
            placed.items[0].area.y < placed.items[1].area.y,
            "{anchor:?}"
        );
    }
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::TopLeft => "top-left",
        Anchor::TopRight => "top-right",
        Anchor::BottomLeft => "bottom-left",
        Anchor::BottomRight => "bottom-right",
    }
}

// APR-SC-26, APR-R-32, APR-INV-13（APR-R-17）：縦・右下 → 2 つ目が下（隅の側）。幅の違う項目は隅の側（右）に揃う
#[test]
fn apr_sc_26_newer_item_is_below_and_aligned_to_anchor_side() {
    let run = Run::started().fill(2);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let placed = frame
        .screen(&primary_only())
        .place(&[text(200, 40), text(100, 40)]);
    let [first, second] = &placed.items[..] else {
        panic!()
    };
    assert!(first.area.bottom() < second.area.y);
    assert_eq!(first.area.right(), second.area.right());
    assert_eq!(placed.window.size.width, first.area.size.width);
}

// APR-SC-70（APR-R-17）：縦・左上 → 2 つ目が下、左上の角は動かず下へ広がり、左に揃う
#[test]
fn apr_sc_70_top_left_grows_downward() {
    let file = "[appearance]\nanchor = top-left\n";
    let one = place_items(
        Run::launched_with(Some(file)).snapshot([]),
        1,
        &primary_only(),
    );
    let two = place_items(
        Run::launched_with(Some(file)).snapshot([]),
        2,
        &primary_only(),
    );
    assert_eq!((one.window.x, one.window.y), (two.window.x, two.window.y));
    assert!(two.window.bottom() > one.window.bottom());
    assert_eq!(two.items[0].area.x, 0);
}

// APR-SC-81（APR-R-35、APR-INV-3）：縦で作業領域の高さに収まらない項目に当たったら、それより古い項目を描かない。
// 最も新しい項目は必ず描く（Q-APR-19 で決定）
#[test]
fn apr_sc_81_items_beyond_work_area_height_are_not_drawn() {
    let run = Run::started().fill(5);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let placed = frame.screen(&primary_only()).place(&[text(100, 300); 5]);
    let indices: Vec<usize> = placed.items.iter().map(|item| item.index).collect();
    assert_eq!(indices, [2, 3, 4], "最も新しい項目は描く");
    assert!(placed.window.y >= 0 && placed.window.bottom() <= 1040);
    assert_eq!(frame.items.len(), 5, "表示列からは消さない");
}

// APR-SC-82（APR-R-35 の境界）：高さの合計が作業領域の高さちょうどなら、すべて描く
#[test]
fn apr_sc_82_items_exactly_filling_work_area_height_are_all_drawn() {
    let run = Run::started().fill(2);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let monitors = primary_only();
    let screen = frame.screen(&monitors);
    // 枠の上下の余白の合計と、項目の間隔
    let pad = screen.place(&[text(100, 100)]).window.size.height - 100;
    let gap = screen.place(&[text(100, 100); 2]).window.size.height - 2 * (100 + pad);
    let newer = 1040 - (100 + pad) - gap - pad;
    let placed = screen.place(&[text(100, 100), text(100, newer)]);
    assert_eq!(placed.items.len(), 2);
    assert_eq!(placed.window.size.height, 1040);
}

/// 枠の左右の余白の合計（主モニタ・既定の文字サイズ）。
fn padding_x(screen: &jockey_app::Screen<'_>) -> u32 {
    screen.place(&[text(100, 40)]).window.size.width - 100
}

// APR-SC-85（APR-R-35、APR-INV-3）：縦で作業領域の幅に 1 px 収まらない項目があれば、その項目と
// それより古い項目を描かない（古い項目が幅に収まっても描かない）
#[test]
fn apr_sc_85_item_one_px_wider_than_work_area_and_older_are_not_drawn() {
    let run = Run::started().fill(3);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let monitors = primary_only();
    let screen = frame.screen(&monitors);
    let too_wide = 1920 + 1 - padding_x(&screen);
    let placed = screen.place(&[text(100, 40), text(too_wide, 40), text(100, 40)]);
    let indices: Vec<usize> = placed.items.iter().map(|item| item.index).collect();
    assert_eq!(indices, [2]);
    assert!(placed.window.x >= 0 && placed.window.right() <= 1920);
    assert_eq!(frame.items.len(), 3, "表示列からは消さない");
}

// APR-SC-86（APR-R-35 の幅の境界）：枠の幅が作業領域の幅ちょうどなら描く
#[test]
fn apr_sc_86_item_exactly_as_wide_as_work_area_is_drawn() {
    let run = Run::started().fill(2);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let monitors = primary_only();
    let screen = frame.screen(&monitors);
    let exact = 1920 - padding_x(&screen);
    let placed = screen.place(&[text(exact, 40), text(100, 40)]);
    assert_eq!(placed.items.len(), 2);
    assert_eq!((placed.window.x, placed.window.size.width), (0, 1920));
}

// APR-SC-87（APR-R-35 の例外、APR-INV-3 の例外）：最も新しい項目だけで作業領域より幅広いときは、
// その項目だけを描き、左端を作業領域の左端に揃える
#[test]
fn apr_sc_87_newest_wider_than_work_area_is_drawn_alone_at_left_edge() {
    let run = Run::started().fill(2);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let placed = frame
        .screen(&primary_only())
        .place(&[text(100, 40), text(2000, 40)]);
    let indices: Vec<usize> = placed.items.iter().map(|item| item.index).collect();
    assert_eq!(indices, [1]);
    assert_eq!(placed.window.x, 0);
    assert!(placed.window.bottom() <= 1040);
}

// ---- S-APR-3 文字サイズを変える ----

// APR-SC-18（APR-R-12）：24 pt → 48 pt で、右下の角は動かず、余白も同じ比率で大きくなる
#[test]
fn apr_sc_18_larger_text_grows_from_anchor() {
    let small = place_items(Run::started(), 1, &primary_only());
    let file = "[appearance]\ntext_size = 48\n";
    let large = place_items(
        Run::launched_with(Some(file)).snapshot([]),
        1,
        &primary_only(),
    );
    assert_eq!(
        (small.window.right(), small.window.bottom()),
        (large.window.right(), large.window.bottom())
    );
    let padding = |placed: &Placed| placed.items[0].text.x - placed.items[0].area.x;
    assert_eq!(padding(&large), 2 * padding(&small));
}

// ---- S-APR-7 変えたらすぐ反映して保存する ----

// APR-SC-51（APR-R-18 の R1）：R1 には見本がなく、変えた時点で表示中の項目が再起動なしで変わる
#[test]
fn apr_sc_51_r1_edit_changes_overlay_at_once() {
    let edited = Run::started()
        .fill(1)
        .open_settings()
        .edit_settings(settings(MonitorRef::Primary, Anchor::BottomRight, 48));
    assert!(edited.effects.contains(&Effect::Redraw));
    let frame = edited.engine.frame(jockey_app::Millis::from_ms(edited.now));
    assert_eq!(frame.items.len(), 1, "見本ではなく表示中の項目");
    assert_eq!(frame.screen(&primary_only()).font_size(), 64.0);
}

// APR-SC-29（APR-R-19）：変えると、ファイルに 48 が書かれ、再起動なしで 48 pt になり、ウィンドウは開いたまま
#[test]
fn apr_sc_29_edit_writes_file_and_applies() {
    let run = Run::started().open_settings().edit_settings(settings(
        MonitorRef::Primary,
        Anchor::BottomRight,
        48,
    ));
    assert!(run.written().unwrap().contains("text_size = 48"));
    assert!(run.effects.contains(&Effect::Redraw));
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    assert_eq!(frame.screen(&primary_only()).font_size(), 64.0);
    let run = run.open_settings();
    assert_eq!(
        run.effects,
        [Effect::FocusSettings],
        "保存してもウィンドウは開いたまま"
    );
}

// APR-SC-30（APR-R-19、APR-INV-6）：閉じても変えた値のまま（捨てる編集はない）
#[test]
fn apr_sc_30_close_keeps_edited_value() {
    let run = Run::started()
        .open_settings()
        .edit_settings(settings(MonitorRef::Primary, Anchor::BottomRight, 48))
        .close_settings();
    assert_eq!(
        run.effects,
        [Effect::CloseSettings],
        "閉じるだけで、書き直さない"
    );
    assert_eq!(
        effective(run),
        settings(MonitorRef::Primary, Anchor::BottomRight, 48),
        "開き直すと変えた値"
    );
}

// APR-SC-80（APR-R-19、APR-R-22）：前と同じ値なら書かず描き直さない。開いて閉じるだけではファイルを作らない
#[test]
fn apr_sc_80_unchanged_value_is_not_written() {
    let run = Run::started().open_settings();
    assert_eq!(run.written(), None);
    let run = run.edit_settings(Settings::default());
    assert!(run.effects.is_empty());
    let run = run
        .edit_settings(settings(MonitorRef::Primary, Anchor::TopLeft, 24))
        .edit_settings(settings(MonitorRef::Primary, Anchor::TopLeft, 24));
    assert!(run.effects.is_empty(), "2 回目は同じ値");
    let run = run.close_settings();
    assert_eq!(run.written(), None);
}

// APR-SC-31（APR-R-20）：保存できなければ知らせ、表示は変えた値のまま。次に変えたときに書き直す
#[test]
fn apr_sc_31_failed_save_notifies_and_keeps_applied_value() {
    let run = Run::started()
        .open_settings()
        .edit_settings_unsaved(settings(MonitorRef::Primary, Anchor::BottomRight, 48));
    assert!(run.effects.contains(&Effect::Notify(Notice::SaveFailed)));
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    assert_eq!(frame.screen(&primary_only()).font_size(), 64.0);
    let run = run.edit_settings(settings(MonitorRef::Primary, Anchor::TopLeft, 48));
    let written = run.written().unwrap();
    assert!(written.contains("text_size = 48") && written.contains("anchor = top-left"));
    assert!(!run.effects.contains(&Effect::Notify(Notice::SaveFailed)));
}

// APR-INV-6：設定ウィンドウを開いていないときは変えられない
#[test]
fn apr_inv_6_no_edit_without_settings_window() {
    let run = Run::started().edit_settings(settings(MonitorRef::Primary, Anchor::TopLeft, 48));
    assert_eq!(run.written(), None);
    assert_eq!(effective(run), Settings::default());
}

// ---- S-APR-5 の R1 の固定値（表示時間 2.0 秒・フェード 0.3 秒。OV-R-4） ----

// APR-SC-24（APR-R-16）：フェード中の A は不透明に戻らずそのまま消え、もう一度押した A は新しい項目として離した時点から数える
#[test]
fn apr_sc_24_repress_during_fade_adds_new_item() {
    let run = Run::started().tap_char(ch('A'), 'a').wait(2150);
    assert_eq!(run.opacities(), [0.5]);
    let run = run.tap_char(ch('A'), 'a');
    let released = run.now;
    assert_eq!(run.texts(), strs(&["a", "a"]));
    assert!(run.opacities()[0] < 0.5, "フェード中の項目は戻らない");
    let run = run.wait(200);
    assert_eq!(run.texts(), strs(&["a"]), "古い項目はそのまま消える");
    let rest = released + 2150 - run.now;
    let run = run.wait(rest);
    assert_eq!(
        run.opacities(),
        [0.5],
        "新しい項目は離した時点から 2.0 秒後に薄くなり始める"
    );
}

// APR-SC-41（APR-R-16、OV-R-2）：押下中の項目もフェード中の項目も、表示停止に入るとすぐ消える
#[test]
fn apr_sc_41_stop_removes_held_and_fading_items() {
    let run = Run::started()
        .tap_char(ch('A'), 'a')
        .wait(2150)
        .press(ARROW_RIGHT);
    let opacities = run.opacities();
    assert!(opacities[0] < 1.0 && opacities[1] == 1.0, "{opacities:?}");
    let run = run.toggle_pause();
    assert!(run.texts().is_empty());
}

// ---- S-APR-7 終了をまたいで残る値 ----

// APR-SC-42、APR-SC-43（APR-R-27、APR-INV-6、APR-R-20）：終了して起動し直すと、書けたファイルの値で表示する。
// 書けなかったときは前のファイルの値に戻る（終了の確認は Shell の担当で、実機で確かめる）
#[test]
fn apr_sc_42_43_restart_shows_what_was_saved() {
    let saved_24 = "[appearance]\r\ntext_size = 24\r\n";
    let edited = settings(MonitorRef::Primary, Anchor::BottomRight, 48);
    let saved = Run::launched_with(Some(saved_24))
        .snapshot([])
        .open_settings()
        .edit_settings(edited.clone());
    let file = saved.written().unwrap().to_owned();
    assert_eq!(effective(Run::launched_with(Some(&file))), edited);
    let unsaved = Run::launched_with(Some(saved_24))
        .snapshot([])
        .open_settings()
        .edit_settings_unsaved(edited);
    assert!(
        unsaved
            .effects
            .contains(&Effect::Notify(Notice::SaveFailed))
    );
    assert_eq!(
        effective(Run::launched_with(Some(saved_24)))
            .appearance
            .text_size
            .pt(),
        24
    );
}

// APR-SC-84（APR-R-19、APR-R-20）：閉じるときに確定した値は表示に効き、書けなかったことは閉じた後でも知らせる
// （確定していない欄の値を閉じる前に渡すのと、閉じた後の知らせをメッセージボックスで出すのは Shell の担当）
#[test]
fn apr_sc_84_save_failure_after_close_is_notified() {
    let edited = settings(MonitorRef::Primary, Anchor::BottomRight, 40);
    let run = Run::started().open_settings().send(jockey_app::Event::Ui(
        jockey_app::UiCommand::EditSettings(edited.clone()),
    ));
    assert!(run.written().is_some());
    let run = run.close_settings();
    assert_eq!(run.effects, [Effect::CloseSettings]);
    let run = run.send(jockey_app::Event::SaveDone(Err(jockey_app::SaveFailed)));
    assert_eq!(run.effects, [Effect::Notify(Notice::SaveFailed)]);
    assert_eq!(effective(run), edited);
}

// ---- S-APR-9 保存と復元 ----

// APR-SC-33（APR-R-22）：設定ファイルがなければ既定値（主モニタ・右下・24 pt）で、何も書かない
#[test]
fn apr_sc_33_no_file_starts_with_defaults() {
    let run = Run::launched();
    assert_eq!(run.effects, [Effect::RequestPressedSnapshot]);
    assert_eq!(settings_doc::load(None), Loaded::default());
    let defaults = AppearanceSettings::default();
    assert_eq!(defaults.monitor, MonitorRef::Primary);
    assert_eq!(defaults.anchor, Anchor::BottomRight);
    assert_eq!(defaults.text_size.pt(), 24);
}

// APR-SC-34（APR-R-23）：形式が壊れていれば全項目を既定値で起動して知らせ、ファイルは書かない
#[test]
fn apr_sc_34_broken_file_starts_with_defaults_and_notifies() {
    let run = Run::launched_with(Some("[appearance]\r\ntext_size = 48\r\nanch"));
    assert_eq!(
        run.effects,
        [
            Effect::RequestPressedSnapshot,
            Effect::Notify(Notice::SettingsBroken)
        ]
    );
    assert_eq!(effective(run), Settings::default());
}

// APR-R-23（ADR-0008）：全体が読めないもの
#[test]
fn apr_r_23_broken_documents() {
    let broken: [&[u8]; 4] = [
        b"[appearance]\ntext_size = 48\nanch",
        b"[appearance\ntext_size = 48\n",
        b"[appearance]\ntext_size = \xff\n",
        b"\xef\xbb",
    ];
    for bytes in broken {
        let loaded = settings_doc::load(Some(bytes));
        assert_eq!(loaded.warnings, [Warning::Broken], "{bytes:?}");
        assert_eq!(loaded.settings, Settings::default());
    }
}

// APR-SC-35（APR-R-24, APR-R-25）：範囲外の項目だけ既定値にし、他はファイルどおり。知らせない
#[test]
fn apr_sc_35_out_of_range_item_alone_falls_back() {
    let file = "[appearance]\nmonitor = primary\nanchor = top-left\ntext_size = 500\n";
    let loaded = load(file);
    assert_eq!(
        loaded.settings,
        settings(MonitorRef::Primary, Anchor::TopLeft, 24)
    );
    assert_eq!(loaded.warnings, [Warning::Invalid(Field::TextSize)]);
    let run = Run::launched_with(Some(file));
    assert_eq!(
        run.effects,
        [Effect::RequestPressedSnapshot],
        "起動では書かない"
    );
}

// APR-R-24, APR-INV-2：型違いの値は項目ごとに既定値
#[test]
fn apr_r_24_wrong_type_values_fall_back_per_item() {
    let loaded = load("[appearance]\nmonitor =\nanchor = middle\ntext_size = big\n");
    assert_eq!(loaded.settings, Settings::default());
    assert_eq!(
        loaded.warnings,
        [
            Warning::Invalid(Field::Monitor),
            Warning::Invalid(Field::Anchor),
            Warning::Invalid(Field::TextSize)
        ]
    );
}

// APR-SC-36・APR-SC-56（APR-R-24, APR-R-31）：一部の項目だけのファイルは、足りない項目を知らせずに既定値
#[test]
fn apr_sc_36_missing_items_are_defaults_without_warning() {
    let loaded = load("[appearance]\ntext_size = 32\n");
    assert_eq!(
        loaded.settings,
        settings(MonitorRef::Primary, Anchor::BottomRight, 32)
    );
    assert!(loaded.warnings.is_empty());
    assert_eq!(load(""), Loaded::default());
}

// APR-SC-37（APR-R-24）：知らない節・項目は無視し、他の項目は読む
#[test]
fn apr_sc_37_unknown_items_are_ignored() {
    let loaded = load(
        "[appearance]\nfont = Meiryo UI\ntext_size = 40\n[grouping]\nenabled = true\n[other]\ntext_size = 10\n",
    );
    assert_eq!(
        loaded.settings,
        settings(MonitorRef::Primary, Anchor::BottomRight, 40)
    );
    assert!(loaded.warnings.is_empty());
}

// APR-R-22, APR-R-24（ADR-0008）：BOM・CRLF と LF・注釈・前後の空白を読み、同じ項目は後の値を使う。節の外の項目は知らない項目
#[test]
fn apr_r_22_document_syntax() {
    let file = "\u{feff}text_size = 10\r\n; 注釈\r\n  # 注釈\r\n\r\n [ appearance ] \r\n  text_size=30  \ntext_size = 40\r\n";
    let loaded = load(file);
    assert_eq!(loaded.settings.appearance.text_size.pt(), 40);
    assert!(loaded.warnings.is_empty());
}

// APR-SC-38（APR-R-26、APR-INV-7。ADR-0008）：書くのは CRLF の 3 項目だけで、入力内容や見本は書かない
#[test]
fn apr_sc_38_written_document_contains_only_settings() {
    let run = Run::started()
        .tap_char(ch('P'), 'p')
        .open_settings()
        .edit_settings(settings(external(), Anchor::TopRight, 30));
    assert_eq!(
        run.written().unwrap(),
        format!("[appearance]\r\nmonitor = {EXTERNAL}\r\nanchor = top-right\r\ntext_size = 30\r\n")
    );
}

// APR-R-22（ADR-0008）：書いた文書を読むと同じ値になる（すべての隅・文字サイズ・表示先）。次回の起動で同じ値に戻る
#[test]
fn apr_r_22_written_document_reads_back_same() {
    let monitors = [
        MonitorRef::Primary,
        external(),
        MonitorRef::Monitor(MonitorId::new("a = b ; [c]").unwrap()),
    ];
    let anchors = [
        Anchor::TopLeft,
        Anchor::TopRight,
        Anchor::BottomLeft,
        Anchor::BottomRight,
    ];
    for monitor in &monitors {
        for anchor in anchors {
            for size in TextSize::MIN..=TextSize::MAX {
                let saved = settings(monitor.clone(), anchor, size);
                // 前と違う値にしてから変える（同じ値なら書かない。APR-SC-80）
                let other = match anchor {
                    Anchor::TopLeft => Anchor::TopRight,
                    _ => Anchor::TopLeft,
                };
                let run = Run::started()
                    .open_settings()
                    .edit_settings(settings(monitor.clone(), other, size))
                    .edit_settings(saved.clone());
                let loaded = load(run.written().unwrap());
                assert_eq!(
                    loaded,
                    Loaded {
                        settings: saved,
                        warnings: vec![]
                    }
                );
            }
        }
    }
}

// APR-R-22（ADR-0008）：設定ファイルの 1 行として同じモニタの指定に読み戻せない識別子は作れない（「primary」は
// 主モニタの指定に化けるので作れない。大小文字は読み取りと同じく区別し、「Primary」は作れる）
#[test]
fn apr_r_22_monitor_id_must_survive_a_line() {
    for id in ["", " a", "a ", "a\nb", "a\rb", "a\tb", "primary"] {
        assert_eq!(MonitorId::new(id), None, "{id:?}");
    }
}

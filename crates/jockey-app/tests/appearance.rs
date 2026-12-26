//! F4 見た目と位置のシナリオのうち R1 の部分（appearance.md の S-APR-1・S-APR-3・S-APR-7・S-APR-9）と、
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

/// ファイルの中身で起動した後の設定（`Engine` の外から見えるのは保存の文書なので、開いて保存して読む）。
fn effective(run: Run) -> Settings {
    let run = run.open_settings();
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

// APR-SC-26（APR-R-17）：縦・右下 → 2 つ目が下（隅の側）。幅の違う項目は隅の側（右）に揃う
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

// APR-INV-3：縦で作業領域の高さに収まらないときは、収まるまで古い項目を描かない（暫定。新しい疑問）
#[test]
fn apr_inv_3_items_beyond_work_area_height_are_not_drawn() {
    let run = Run::started().fill(5);
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    let placed = frame.screen(&primary_only()).place(&[text(100, 300); 5]);
    let indices: Vec<usize> = placed.items.iter().map(|item| item.index).collect();
    assert_eq!(indices, [2, 3, 4], "最も新しい項目は描く");
    assert!(placed.window.y >= 0 && placed.window.bottom() <= 1040);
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

// ---- S-APR-7 保存と取り消し ----

// APR-SC-51（APR-R-18 の R1）：変えただけでは表示は変わらず、保存すると再起動なしで変わる
#[test]
fn apr_sc_51_r1_edit_does_not_change_overlay_until_saved() {
    let edited = Run::started().open_settings().edit_settings(settings(
        MonitorRef::Primary,
        Anchor::BottomRight,
        48,
    ));
    assert!(
        edited.effects.is_empty(),
        "描き直さず、ファイルにも書かない（APR-INV-6）"
    );
    let before = place_items(edited, 1, &primary_only());
    assert_eq!(before, place_items(Run::started(), 1, &primary_only()));
}

// APR-SC-29（APR-R-19）：保存すると、ファイルに 48 が書かれ、再起動なしで 48 pt になる
#[test]
fn apr_sc_29_save_writes_file_and_applies() {
    let run = Run::started()
        .open_settings()
        .edit_settings(settings(MonitorRef::Primary, Anchor::BottomRight, 48))
        .save_settings(true);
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

// APR-SC-30（APR-R-19、APR-INV-6）：取り消すと編集中の値を捨て、表示もファイルも変えない
#[test]
fn apr_sc_30_cancel_discards_draft() {
    let run = Run::started()
        .open_settings()
        .edit_settings(settings(MonitorRef::Primary, Anchor::BottomRight, 48))
        .close_settings();
    assert_eq!(run.effects, [Effect::CloseSettings]);
    assert_eq!(
        effective(run),
        Settings::default(),
        "開き直すと保存済みの値"
    );
}

// APR-SC-31（APR-R-20）：保存できなければ知らせ、変更は設定ウィンドウに残り、表示は保存済みのまま
#[test]
fn apr_sc_31_failed_save_keeps_draft_and_effective() {
    let draft = settings(MonitorRef::Primary, Anchor::BottomRight, 48);
    let run = Run::started()
        .open_settings()
        .edit_settings(draft.clone())
        .save_settings(false);
    assert!(run.effects.contains(&Effect::Notify(Notice::SaveFailed)));
    assert!(!run.effects.contains(&Effect::Redraw));
    let frame = run.engine.frame(jockey_app::Millis::from_ms(run.now));
    assert_eq!(frame.screen(&primary_only()).font_size(), 32.0);
    let run = run.save_settings(true);
    assert!(
        run.written().unwrap().contains("text_size = 48"),
        "変更は残っていて、保存し直せる"
    );
}

// APR-INV-6：設定ウィンドウを開いていないときは保存も編集もできない
#[test]
fn apr_inv_6_no_draft_without_settings_window() {
    let run = Run::started()
        .edit_settings(settings(MonitorRef::Primary, Anchor::TopLeft, 48))
        .save_settings(true);
    assert_eq!(run.written(), None);
    assert_eq!(effective(run), Settings::default());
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

// APR-R-24：型違いの値は項目ごとに既定値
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

// ADR-0008：BOM・CRLF と LF・注釈・前後の空白を読み、同じ項目は後の値を使う。節の外の項目は知らない項目
#[test]
fn adr_0008_document_syntax() {
    let file = "\u{feff}text_size = 10\r\n; 注釈\r\n  # 注釈\r\n\r\n [ appearance ] \r\n  text_size=30  \ntext_size = 40\r\n";
    let loaded = load(file);
    assert_eq!(loaded.settings.appearance.text_size.pt(), 40);
    assert!(loaded.warnings.is_empty());
}

// ADR-0008：書くのは CRLF の 3 項目だけ（APR-SC-38、APR-R-26、APR-INV-7：入力内容や見本は書かない）
#[test]
fn apr_sc_38_written_document_contains_only_settings() {
    let run = Run::started()
        .tap_char(ch('P'), 'p')
        .open_settings()
        .edit_settings(settings(external(), Anchor::TopRight, 30))
        .save_settings(true);
    assert_eq!(
        run.written().unwrap(),
        format!("[appearance]\r\nmonitor = {EXTERNAL}\r\nanchor = top-right\r\ntext_size = 30\r\n")
    );
}

// ADR-0008：書いた文書を読むと同じ値になる（すべての隅・文字サイズ・表示先）
#[test]
fn adr_0008_round_trip() {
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
                let run = Run::started()
                    .open_settings()
                    .edit_settings(saved.clone())
                    .save_settings(true);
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

// ADR-0008：設定ファイルの 1 行として読み戻せないモニタの識別子は作れない
#[test]
fn adr_0008_monitor_id_must_survive_a_line() {
    for id in ["", " a", "a ", "a\nb", "a\rb", "a\tb"] {
        assert_eq!(MonitorId::new(id), None, "{id:?}");
    }
}

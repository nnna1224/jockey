//! 構成 10 節（ARC-HC）：`engine.rs` は流れだけを持ち、domain の機能を直接使わない。流れどうしは呼ばない（構成 6 節）。
#![allow(
    clippy::disallowed_methods,
    reason = "検査のテストはソースを読む。製品のコードではない"
)]

use std::fs;
use std::path::Path;

fn source(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(path)).unwrap()
}

fn use_lines(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("use "))
}

#[test]
fn arc_hc_engine_uses_only_flows_frame_event_and_shared() {
    let allowed = [
        "use alloc::",
        "use crate::event::",
        "use crate::flows::",
        "use crate::frame::",
        "use crate::settings_doc::",
        "use jockey_domain::shared::",
    ];
    for line in use_lines(&source("engine.rs")) {
        assert!(
            allowed.iter().any(|prefix| line.starts_with(prefix)),
            "engine.rs: {line}"
        );
    }
}

#[test]
fn arc_hc_flows_do_not_call_each_other() {
    let flows = [
        "control_flow",
        "key_flow",
        "mouse_flow",
        "settings_flow",
        "stop_flow",
    ];
    for flow in flows {
        let source = source(&format!("flows/{flow}.rs"));
        for other in flows.iter().filter(|other| **other != flow) {
            assert!(
                !source.contains(&format!("{other}::")),
                "{flow} が {other} を呼んでいる"
            );
        }
    }
}

/// `dir` の下の .rs をすべて読む（パスと中身）。
fn rust_sources(dir: &Path) -> Vec<(String, String)> {
    let mut sources = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources.extend(rust_sources(&path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            sources.push((
                path.display().to_string(),
                fs::read_to_string(&path).unwrap(),
            ));
        }
    }
    sources
}

// KEY-R-17, KEY-INV-13, MOU-R-8, MOU-INV-5：入力を扱う domain と app は `no_std` で std を使わないので、
// ファイルにもネットワークにも触れられない（入力を受け取る Shell の側は NFR-3 の品質特性のシナリオで確かめる）
#[test]
fn key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    for crate_dir in [manifest.to_path_buf(), manifest.join("../jockey-domain")] {
        let src = crate_dir.join("src");
        assert!(
            fs::read_to_string(src.join("lib.rs"))
                .unwrap()
                .contains("#![no_std]"),
            "{}",
            src.display()
        );
        for (path, source) in rust_sources(&src) {
            assert!(!source.contains("extern crate std"), "{path}");
        }
    }
}

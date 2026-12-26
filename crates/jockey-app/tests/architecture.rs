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

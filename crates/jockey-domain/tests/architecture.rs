//! 構成 10 節（ARC-VS）：domain の中の機能どうしは参照しない。使ってよいのは `display` と `shared` だけ（構成 6 節）。
#![allow(
    clippy::disallowed_methods,
    reason = "検査のテストはソースを読む。製品のコードではない"
)]

use std::fs;
use std::path::Path;

/// モジュールと、そのモジュールが `crate::` で参照してよいモジュール。
const ALLOWED: [(&str, &[&str]); 6] = [
    ("appearance", &["shared"]),
    ("shared", &[]),
    ("display", &["shared"]),
    ("key", &["shared"]),
    ("mouse", &["shared"]),
    ("control", &["shared"]),
];

fn crate_refs(source: &str) -> Vec<String> {
    source
        .match_indices("crate::")
        .map(|(at, prefix)| {
            source[at + prefix.len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        })
        .collect()
}

#[test]
fn arc_vs_domain_modules_depend_only_on_allowed_modules() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for (module, allowed) in ALLOWED {
        let source = fs::read_to_string(src.join(format!("{module}.rs"))).unwrap();
        for used in crate_refs(&source) {
            assert!(
                allowed.contains(&used.as_str()),
                "{module} が {used} を参照している"
            );
        }
    }
}

#[test]
fn arc_vs_every_domain_module_is_checked() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut modules: Vec<String> = fs::read_dir(src)
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .path()
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name != "lib")
        .collect();
    modules.sort();
    let mut checked: Vec<&str> = ALLOWED.iter().map(|(module, _)| *module).collect();
    checked.sort();
    assert_eq!(modules, checked);
}

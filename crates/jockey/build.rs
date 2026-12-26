//! マニフェスト（PerMonitorV2・asInvoker）・アイコン・版の情報を MinGW の windres で exe に埋め込む（ADR-0007）。

use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=jockey.rc");
    println!("cargo:rerun-if-changed=jockey.exe.manifest");
    println!("cargo:rerun-if-changed=../../assets/icon/jockey.ico");
    println!("cargo:rerun-if-changed=../../assets/icon/jockey-paused.ico");
    // test-core（Linux 向け）でこのクレートは作らないが、Windows 以外では何もしない
    if env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }
    let object = PathBuf::from(env::var("OUT_DIR")?).join("jockey-res.o");
    // 版の情報（VERSIONINFO）の番号は Cargo.toml の version から渡す（版を 1 か所で決める）
    let mut defines = vec![format!(
        "-DJOCKEY_VERSION=\\\"{}.0\\\"",
        env::var("CARGO_PKG_VERSION")?
    )];
    for part in ["MAJOR", "MINOR", "PATCH"] {
        let value = env::var(format!("CARGO_PKG_VERSION_{part}"))?;
        defines.push(format!("-DJOCKEY_VERSION_{part}={value}"));
    }
    let status = Command::new("x86_64-w64-mingw32-windres")
        .current_dir(env::var("CARGO_MANIFEST_DIR")?)
        .args(&defines)
        .args(["jockey.rc", "-O", "coff", "-o"])
        .arg(&object)
        .status()?;
    if !status.success() {
        return Err(format!("windres failed: {status}").into());
    }
    // アーカイブではなくオブジェクトを直接渡し、参照されないリソースもリンクさせる
    println!("cargo:rustc-link-arg-bins={}", object.display());
    Ok(())
}

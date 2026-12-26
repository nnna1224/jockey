//! マニフェスト（PerMonitorV2・asInvoker）とアイコンを MinGW の windres で exe に埋め込む（ADR-0007）。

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
    let status = Command::new("x86_64-w64-mingw32-windres")
        .current_dir(env::var("CARGO_MANIFEST_DIR")?)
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

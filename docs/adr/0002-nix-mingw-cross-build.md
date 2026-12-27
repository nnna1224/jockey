# ADR-0002 Nix flake で WSL から Windows 向けにクロスビルドする

## Status
Accepted（2026-12-25）

2026-12-27 追記：配るのは zip で、exe のほかにライセンスの文書（`LICENSE`・`THIRD-PARTY-NOTICES.txt`）を入れる（`tools/package-release.sh`）。動くのに要るのは exe 1 つのまま（NFR-2）。

## Context
- 開発は WSL（NixOS）の上で行う。できる exe は Windows 11 の x64 で動く必要がある（NFR-5）。
- 配るのは exe 1 つで、Windows に標準で入っている DLL 以外に頼らない（NFR-2）。
- 開発環境（Rust のツールチェーン、リンカ、C ランタイム）を、誰がいつ作っても同じものにしたい。
- 確かめるときは、WSL の相互運用で exe を直接起動する。

## Decision
`flake.nix` の devShell でクロスビルドの環境を固定する。いまの `flake.nix` の内容は次のとおり。
- `nixpkgs`（nixos-unstable）と `rust-overlay`（`oxalica/rust-overlay`、nixpkgs を follows）を入力にし、`flake.lock` で版を固定する。
- Rust は `rust-bin.stable.latest.default` に `targets = [ "x86_64-pc-windows-gnu" ]` を足したもの。
- リンカと C ランタイムは `pkgsCross.mingw-msvcrt-x86_64` の `stdenv.cc`（MinGW-w64、msvcrt 版）。
- 環境変数：`CARGO_BUILD_TARGET = x86_64-pc-windows-gnu`、`CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER` に MinGW の `cc`。
- Rust の std は windows-gnu で `libpthread.a` を静的にリンクするので、`CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = -L native=${mingw.windows.pthreads}/lib` でその置き場所を渡す。pthread の DLL は exe に付かない。
- ビルドは `nix develop` の中で `cargo build --release`。exe は `target/x86_64-pc-windows-gnu/release/jockey.exe`。

## Consequences
- 良い：ツールチェーンとリンカが `flake.lock` で固定され、環境の違いでビルドが変わらない。
- 良い：Windows に Visual Studio（MSVC のビルドツール）を入れなくてよい。WSL の中だけでビルドから起動まで済む。
- 良い：当時の試作の exe が取り込む DLL は `kernel32`・`user32`・`oleaut32`・`ntdll`・`msvcrt`・`userenv`・`ws2_32`・`bcryptprimitives` と API セット（`api-ms-win-core-*`）だけで、すべて Windows に標準で入っている（`objdump -p` で確認）。Direct2D・DirectWrite の `d2d1.dll`・`dwrite.dll` も標準の DLL で、`windows` クレートの `raw-dylib` で同じように取り込める見込み（ADR-0005。工程 3 の実験 E-RD-1 で確かめる）。
- 悪い：試作の exe は、JocKey がネットワークを使わなくても Rust の std の部品として `ws2_32.dll` を取り込んでいた。いまの release の exe（LTO・codegen-units 1）は取り込まない（2026-12-26 に `objdump -p` で確認。一覧は [品質特性のシナリオ](../quality.md) の QAS-2-4）が、取り込む DLL はビルドの設定や std の作りで変わりうる。このため「ネットワークに送らない」（NFR-3）は取り込む DLL だけには頼らず、ソースで `std::net` と `Win32_Networking_*` を使わないことで守る（[構成](../architecture/overview.md) の「境界を静的に守る方法」）。`tools/check-nfr.sh` はネットワークの関数を取り込まないことも確かめる。
- 悪い：devShell は `CARGO_BUILD_TARGET` を Windows 向けにしているので、domain と app を Linux 上でテストするには `--target x86_64-unknown-linux-gnu` を付ける必要がある（ADR-0003 の `cargo test-core`）。devShell でホスト向けのビルドが通るかは工程 3 で確かめる（E-MD-1）。足りなければ flake を直す。
- 悪い：exe にリソース（DPI 対応のマニフェストなど。ADR-0007）を埋め込むときは MinGW の `windres` を使う。devShell に `x86_64-w64-mingw32-windres` があることは確かめた（ADR-0007）。埋め込んだマニフェストが効くかは工程 3 で確かめる（E-DPI-1）。
- 悪い：Windows 上の MSVC 向けのデバッガやプロファイラ（PDB 前提のもの）がそのままでは使えない。

## Alternatives
- MSVC ターゲット（`x86_64-pc-windows-msvc`）を Windows 上でビルド：Windows に Visual Studio のビルドツールが要り、WSL の中で完結しない。ツールチェーンの版を flake で固定できない。
- `cargo-xwin`（Linux から MSVC ターゲットへ）：Microsoft の SDK と CRT をダウンロードして使う。SDK のライセンスへの同意が要り、取得物を Nix で固定しにくい。
- MinGW を Nix を使わずに入れる（ディストリビューションのパッケージや rustup のみ）：版の固定が手作業になり、環境ごとに結果が変わりうる。
- UCRT 版の MinGW（`pkgsCross` の UCRT 向けの組）：UCRT は Windows 10 に標準で入っているので候補になるが、いまの flake は msvcrt 版で動いており、替える理由がない。

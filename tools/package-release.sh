#!/usr/bin/env bash
# リリースに置く zip を作る。中身は jockey.exe・LICENSE・THIRD-PARTY-NOTICES.txt。
#
#   nix develop -c tools/package-release.sh
#
# release の exe を作ってから、target/release-package/jockey-<版>-x64.zip と、
# その SHA-256 を書いた jockey-<版>-x64.zip.sha256 を作る。版は Cargo.toml の [workspace.package] の version。
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

for command in cargo zip sha256sum; do
  command -v "$command" >/dev/null || { echo "$command がない（nix develop の中で実行する）" >&2; exit 2; }
done

version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)"/\1/p' Cargo.toml)
[ -n "$version" ] || { echo "Cargo.toml の [workspace.package] に version がない" >&2; exit 2; }

cargo build --release --locked --quiet

exe=target/x86_64-pc-windows-gnu/release/jockey.exe
out=target/release-package
name=jockey-$version-x64.zip
mkdir -p "$out"
# zip は既存の書庫に足すので、前の書庫を消してから作る
rm -f "$out/$name" "$out/$name.sha256"
# -j：フォルダを付けず直下に置く。-X：uid/gid などの余分な属性を入れない
zip -q -j -X "$out/$name" "$exe" LICENSE THIRD-PARTY-NOTICES.txt

(cd "$out" && sha256sum "$name" >"$name.sha256" && cat "$name.sha256")

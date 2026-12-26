#!/usr/bin/env bash
# 品質の要求（NFR-1〜NFR-5）のうち、ソースと release の exe から機械で確かめられるものを検査する。
# シナリオと目標値の正は docs/quality.md。項目の ID（QAS-…）はそこに合わせる。
#
#   nix develop -c tools/check-nfr.sh
#
# release の exe を作ってから（作ってあればそのまま）検査する。1 つでも違反があれば 1 で終わる。
# 検査できない（コマンドがない・コマンドが失敗した・検査の元の一覧が空）ときは 2 で止める。
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
exe=target/x86_64-pc-windows-gnu/release/jockey.exe
# QAS-2-3：exe の大きさの上限（docs/quality.md の Q-QAS-2 で決定）
max_exe_bytes=1048576
failed=0

pass() { printf 'ok    %s\n' "$1"; }
fail() {
  printf 'FAIL  %s\n' "$1"
  [ -n "${2:-}" ] && printf '%s\n' "$2" | sed 's/^/        /'
  failed=1
}
# 検査できないので止める（合格とも不合格とも言えない）
abort() {
  printf 'FAIL  %s\n' "$1"
  exit 2
}
# 一致がなければ合格。一致したら一致した行を出して不合格
expect_none() {
  local label=$1 found=$2
  if [ -z "$found" ]; then pass "$label"; else fail "$label" "$found"; fi
}
# 検査の元にする一覧が空なら止める（空のまま検査すると、何も調べずに合格と出る）
expect_some() {
  [ -n "$2" ] || abort "$1 が空（検査できない）"
}
# コマンドを走らせ、出力を out に入れる。grep・rg の終了コード 1（一致なし）は許し、2 以上（失敗）なら止める
# （`$(… || true)` では、失敗も一致なしと同じ空になり、合格と出る）
lines() {
  local status=0
  out=$("$@") || status=$?
  [ "$status" -le 1 ] || abort "$* が失敗した（終了コード $status）"
}

# 検査に使うコマンドがなければ止める（なければ検査の結果が空になり、合格と出る）
for command in cargo rg x86_64-w64-mingw32-objdump grep sed awk sort tr stat; do
  command -v "$command" >/dev/null || abort "$command がない（nix develop の中で実行する）"
done

cargo build --release --quiet

# --- NFR-2 軽量 ---
bins=$(cargo metadata --no-deps --format-version 1 | grep -o '"kind":\["bin"\],"crate_types":\["bin"\],"name":"[^"]*"' | sed 's/.*"name":"//; s/"$//')
if [ "$bins" = jockey ]; then pass "QAS-2-4 bin ターゲットは jockey の 1 つだけ"; else fail "QAS-2-4 bin ターゲットは jockey の 1 つだけ" "$bins"; fi

packages=$(cargo tree -p jockey -e normal,no-proc-macro --prefix none | sed 's/ .*//' | sort -u)
expect_some "実行時の依存クレートの一覧" "$packages"
lines grep -vE '^(jockey|jockey-app|jockey-domain|windows|windows-[a-z]+)$' <<<"$packages"
expect_none "QAS-2-4 実行時の依存クレートは workspace と windows 系だけ" "$out"

size=$(stat -c %s "$exe")
if [ "$size" -le "$max_exe_bytes" ]; then
  pass "QAS-2-3 exe の大きさ ${size} バイト（上限 ${max_exe_bytes}）"
else
  fail "QAS-2-3 exe の大きさ ${size} バイト（上限 ${max_exe_bytes}）"
fi

imports=$(x86_64-w64-mingw32-objdump -p "$exe")
dlls=$(printf '%s\n' "$imports" | sed -n 's/^\s*DLL Name: //p' | tr 'A-Z' 'a-z' | sort -u)
expect_some "取り込む DLL の一覧（objdump）" "$dlls"
# Windows に標準で入っている DLL だけ（ADR-0002、ADR-0005）。増やすときは標準であることを確かめてからここに足す
lines grep -vE '^(api-ms-win-[a-z0-9-]+|comctl32|d2d1|dwrite|gdi32|kernel32|msvcrt|ntdll|oleaut32|shell32|user32)\.dll$' <<<"$dlls"
expect_none "QAS-2-4 取り込む DLL は Windows 標準のものだけ" "$out"
printf '        取り込む DLL：%s\n' "$(printf '%s\n' "$dlls" | tr '\n' ' ')"

# 取り込む関数の名前（objdump -p の import の表の 3 列目）
functions=$(printf '%s\n' "$imports" | awk 'NF == 4 && $2 == "<none>" { print $4 }' | sort -u)
expect_some "取り込む関数の一覧（objdump）" "$functions"

# --- NFR-1 速度 ---
lines grep -E '^SetWindowsHookEx' <<<"$functions"
expect_none "QAS-1-2 フックを取り込まない（SetWindowsHookEx）" "$out"

# --- NFR-3 安全・NFR-4 痕跡を残さない ---
lines grep -E '^(WSA|socket$|connect$|send$|sendto$|getaddrinfo|GetAddrInfo|Internet|WinHttp|URLDownload)' <<<"$functions"
expect_none "QAS-3-1 ネットワークの関数を取り込まない" "$out"
lines grep -E '^(Reg[A-Z]|SHGetKnownFolderPath|SHGetFolderPath|SHGetSpecialFolder|GetTempPath|GetTempFileName|CreateDirectory|CopyFile)' <<<"$functions"
expect_none "QAS-4-1 レジストリ・特別なフォルダ・一時フォルダの関数を取り込まない" "$out"

features=$(sed -n '/^windows = /,/^\]/p' crates/jockey/Cargo.toml)
expect_some "windows の features の一覧（crates/jockey/Cargo.toml）" "$features"
lines grep -E 'Networking|NetworkManagement|Win32_Web|Registry|Notifications' <<<"$features"
expect_none "QAS-3-1 windows の features にネットワーク・レジストリ・通知がない" "$out"

sources=(crates/jockey/src crates/jockey-app/src crates/jockey-domain/src)
lines rg -n 'std::net|std::process|Networking|WinHttp|WinInet|Win32::System::Registry|\bReg(Open|Create|Set|Delete|Query|Close|Save|Load|Flush)[A-Za-z]*|SHGetKnownFolderPath|SHGetFolderPath|GetTempPath|GetTempFileName|SetWindowsHookEx|UI::Notifications|NIF_INFO' "${sources[@]}"
expect_none "QAS-3-1／QAS-4-1 ソースに禁じた API がない（ネットワーク・プロセス・レジストリ・特別なフォルダ・一時フォルダ・フック・トースト・バルーン）" "$out"
lines rg -l 'Storage::FileSystem' "${sources[@]}"
expect_some "ファイルの API を使うソースの一覧（settings_file.rs が使う）" "$out"
lines grep -v '^crates/jockey/src/settings_file\.rs$' <<<"$out"
expect_none "QAS-3-1／QAS-4-1 ファイルの API（Storage::FileSystem）を使うのは settings_file.rs だけ" "$out"
lines rg -n 'beside_exe\(' crates/jockey/src/settings_file.rs
expect_some "settings_file.rs の beside_exe の呼び出しの一覧" "$out"
lines grep -vE 'beside_exe\((NAME|TEMPORARY)\)|fn beside_exe' <<<"$out"
expect_none "QAS-4-1 settings_file.rs が書くのは exe のフォルダの jockey.ini と jockey.ini.tmp だけ" "$out"

# --- NFR-5 対応する OS ---
for needle in 'PerMonitorV2' 'level="asInvoker"' 'processorArchitecture="amd64"'; do
  if grep -q -a -F "$needle" "$exe"; then pass "QAS-5-1 マニフェストが exe に入っている：$needle"; else fail "QAS-5-1 マニフェストが exe に入っている：$needle"; fi
done
if grep -q "^Magic.*PE32+" <<<"$imports"; then pass "QAS-5-1 exe は x64（PE32+）"; else fail "QAS-5-1 exe は x64（PE32+）"; fi

# NFR-3：配る exe にビルドした人のホームやリポジトリの絶対パスを残さない（flake の --remap-path-prefix と strip）
for needle in "$HOME" "$PWD"; do
  if grep -q -a -F "$needle" "$exe"; then fail "QAS-3-1 exe にビルドした場所のパスがない：$needle"; else pass "QAS-3-1 exe にビルドした場所のパスがない"; fi
done

exit "$failed"

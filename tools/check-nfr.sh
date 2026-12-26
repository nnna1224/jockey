#!/usr/bin/env bash
# 品質の要求（NFR-1〜NFR-5）のうち、ソースと release の exe から機械で確かめられるものを検査する。
# シナリオと目標値の正は docs/quality.md。項目の ID（QAS-…）はそこに合わせる。
#
#   nix develop -c tools/check-nfr.sh
#
# release の exe を作ってから（作ってあればそのまま）検査する。1 つでも違反があれば 1 で終わる。
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
exe=target/x86_64-pc-windows-gnu/release/jockey.exe
# QAS-2-3：exe の大きさの上限（暫定。docs/quality.md の Q-QAS-2）
max_exe_bytes=1048576
failed=0

pass() { printf 'ok    %s\n' "$1"; }
fail() {
  printf 'FAIL  %s\n' "$1"
  [ -n "${2:-}" ] && printf '%s\n' "$2" | sed 's/^/        /'
  failed=1
}
# 一致がなければ合格。一致したら一致した行を出して不合格
expect_none() {
  local label=$1 found=$2
  if [ -z "$found" ]; then pass "$label"; else fail "$label" "$found"; fi
}

cargo build --release --quiet

# --- NFR-2 軽量 ---
bins=$(cargo metadata --no-deps --format-version 1 | grep -o '"kind":\["bin"\],"crate_types":\["bin"\],"name":"[^"]*"' | sed 's/.*"name":"//; s/"$//')
if [ "$bins" = jockey ]; then pass "QAS-2-4 bin ターゲットは jockey の 1 つだけ"; else fail "QAS-2-4 bin ターゲットは jockey の 1 つだけ" "$bins"; fi

packages=$(cargo tree -p jockey -e normal,no-proc-macro --prefix none | sed 's/ .*//' | sort -u)
expect_none "QAS-2-4 実行時の依存クレートは workspace と windows 系だけ" \
  "$(printf '%s\n' "$packages" | grep -vE '^(jockey|jockey-app|jockey-domain|windows|windows-[a-z]+)$' || true)"

size=$(stat -c %s "$exe")
if [ "$size" -le "$max_exe_bytes" ]; then
  pass "QAS-2-3 exe の大きさ ${size} バイト（上限 ${max_exe_bytes}）"
else
  fail "QAS-2-3 exe の大きさ ${size} バイト（上限 ${max_exe_bytes}）"
fi

imports=$(x86_64-w64-mingw32-objdump -p "$exe")
dlls=$(printf '%s\n' "$imports" | sed -n 's/^\s*DLL Name: //p' | tr 'A-Z' 'a-z' | sort -u)
# Windows に標準で入っている DLL だけ（ADR-0002、ADR-0005）。増やすときは標準であることを確かめてからここに足す
expect_none "QAS-2-4 取り込む DLL は Windows 標準のものだけ" \
  "$(printf '%s\n' "$dlls" | grep -vE '^(api-ms-win-[a-z0-9-]+|comctl32|d2d1|dwrite|gdi32|kernel32|msvcrt|ntdll|oleaut32|shell32|user32)\.dll$' || true)"
printf '        取り込む DLL：%s\n' "$(printf '%s\n' "$dlls" | tr '\n' ' ')"

# 取り込む関数の名前（objdump -p の import の表の 3 列目）
functions=$(printf '%s\n' "$imports" | awk 'NF == 4 && $2 == "<none>" { print $4 }' | sort -u)
if [ -z "$functions" ]; then fail "取り込む関数の一覧を objdump から読めない（下の import の検査が意味をなさない）"; fi

# --- NFR-1 速度 ---
expect_none "QAS-1-2 フックを取り込まない（SetWindowsHookEx）" \
  "$(printf '%s\n' "$functions" | grep -E '^SetWindowsHookEx' || true)"

# --- NFR-3 安全・NFR-4 痕跡を残さない ---
expect_none "QAS-3-1 ネットワークの関数を取り込まない" \
  "$(printf '%s\n' "$functions" | grep -E '^(WSA|socket$|connect$|send$|sendto$|getaddrinfo|GetAddrInfo|Internet|WinHttp|URLDownload)' || true)"
expect_none "QAS-4-1 レジストリ・特別なフォルダ・一時フォルダの関数を取り込まない" \
  "$(printf '%s\n' "$functions" | grep -E '^(Reg[A-Z]|SHGetKnownFolderPath|SHGetFolderPath|SHGetSpecialFolder|GetTempPath|GetTempFileName|CreateDirectory|CopyFile)' || true)"

features=$(sed -n '/^windows = /,/^\]/p' crates/jockey/Cargo.toml)
expect_none "QAS-3-1 windows の features にネットワーク・レジストリ・通知がない" \
  "$(printf '%s\n' "$features" | grep -E 'Networking|NetworkManagement|Win32_Web|Registry|Notifications' || true)"

sources=(crates/jockey/src crates/jockey-app/src crates/jockey-domain/src)
expect_none "QAS-3-1／QAS-4-1 ソースに禁じた API がない（ネットワーク・プロセス・レジストリ・特別なフォルダ・一時フォルダ・フック・トースト・バルーン）" \
  "$(rg -n 'std::net|std::process|Networking|WinHttp|WinInet|Win32::System::Registry|\bReg(Open|Create|Set|Delete|Query|Close|Save|Load|Flush)[A-Za-z]*|SHGetKnownFolderPath|SHGetFolderPath|GetTempPath|GetTempFileName|SetWindowsHookEx|UI::Notifications|NIF_INFO' "${sources[@]}" || true)"
expect_none "QAS-3-1／QAS-4-1 ファイルの API（Storage::FileSystem）を使うのは settings_file.rs だけ" \
  "$(rg -n -l 'Storage::FileSystem' "${sources[@]}" | grep -v '^crates/jockey/src/settings_file\.rs$' || true)"
expect_none "QAS-4-1 settings_file.rs が書くのは exe のフォルダの jockey.ini と jockey.ini.tmp だけ" \
  "$(rg -n 'beside_exe\(' crates/jockey/src/settings_file.rs | grep -vE 'beside_exe\((NAME|TEMPORARY)\)|fn beside_exe' || true)"

# --- NFR-5 対応する OS ---
for needle in 'PerMonitorV2' 'level="asInvoker"' 'processorArchitecture="amd64"'; do
  if grep -q -a -F "$needle" "$exe"; then pass "QAS-5-1 マニフェストが exe に入っている：$needle"; else fail "QAS-5-1 マニフェストが exe に入っている：$needle"; fi
done
if grep -q "^Magic.*PE32+" <<<"$imports"; then pass "QAS-5-1 exe は x64（PE32+）"; else fail "QAS-5-1 exe は x64（PE32+）"; fi

exit "$failed"

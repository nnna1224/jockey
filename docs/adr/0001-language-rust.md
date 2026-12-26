# ADR-0001 言語に Rust を使う

## Status
Accepted（2026-12-25）

## Context
- JocKey は常駐して全体の入力を受け、画面に重ねて表示する Windows 向けツールである（[要件の全体像](../requirements/overview.md)）。
- 品質の要求：NFR-1 速度（入力から表示までの遅れを感じさせず、システム全体の入力を遅らせない）、NFR-2 軽量（常駐中の CPU・メモリの負担がほとんどなく、exe 1 つで動く）、NFR-3 安全（入力内容を残さず、送らない）、NFR-5（Windows 10 1703 以降と Windows 11 の x64）。
- 入力の受け取り（ADR-0004）と描画（ADR-0005）には Win32・Direct2D・DirectWrite を直接呼ぶ必要がある。
- 状態遷移の仕様（F1〜F6 の型・関数・不変条件）が多く、型で不正な状態を防げる言語だと仕様をコードへ写しやすい。

## Decision
Rust（edition 2024、stable）で書く。Win32 と COM の呼び出しには Microsoft の `windows` クレートを使う（いまの `Cargo.toml` は 0.101）。

## Consequences
- 良い：ガベージコレクタもランタイムも持たないので、常駐中のメモリが小さく、止まる時間がない（NFR-1, NFR-2）。
- 良い：依存を静的にリンクした exe 1 つになる。追加のランタイム（.NET など）のインストールがいらない（NFR-2）。
- 良い：所有権と型で、メモリ破壊とデータ競合をコンパイル時に防げる。入力スレッドとメインスレッドの受け渡し（ADR-0006）で特に効く。
- 良い：`#![no_std]` と依存の有無をクレートごとに決められるので、Domain が Win32 やファイルに触れないことをコンパイラに守らせられる（ADR-0003、NFR-3）。
- 良い：`windows` クレートは Win32 と COM（Direct2D・DirectWrite を含む）を型付きで生成し、`raw-dylib` でリンクするのでインポートライブラリがいらない。MinGW でのクロスビルド（ADR-0002）と相性がよい。
- 悪い：Win32 の呼び出しは `unsafe` になる。`unsafe` は Shell のクレートだけに置き、domain と app は `#![forbid(unsafe_code)]` にする（ADR-0003）。
- 悪い：コンパイルが遅い。重い `windows` クレートを domain と app のテストでビルドしないことで和らげる（ADR-0003）。

## Alternatives
- C++（Win32 を直接）：速さと軽さは同じだが、メモリ安全をコンパイラが守らない。入力内容を扱う常駐ツールで、メモリ破壊の不具合は NFR-3 の事故につながりうる。
- C#／.NET（WinForms・WPF）：.NET ランタイムのインストールか、自己完結の大きな配布物が要り、NFR-2 の「exe 1 つ・軽量」に合わない。NativeAOT でも exe が大きく、GC による停止がある。
- Go：GC による停止があり、Win32 は `syscall` 経由で型が弱い。COM（Direct2D）の扱いが重い。
- Zig：C の API を直接扱え軽いが、1.0 前で言語と標準ライブラリの変更が続いており、Windows 向けのライブラリも少ない。

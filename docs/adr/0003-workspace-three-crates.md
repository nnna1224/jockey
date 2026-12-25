# ADR-0003 Cargo workspace を層ごとの 3 クレートに分ける

## Status
Accepted（2026-12-25）

## Context
- 採用した原則（[AGENTS.md](../../AGENTS.md)）：ARC-MM（デプロイ単位は 1 つ。境界をディレクトリ・公開範囲・静的検査で守る）、ARC-VS（機能で縦に切り、依存は Ui → Application → Domain の一方向。Domain は外部や UI に依存しない）、ARC-HC（上位は流れだけ）、ARC-SOLID（抽象は差し替える要件があるときだけ）。
- 配るのは exe 1 つ（NFR-2）。入力内容をファイルに残さず、ネットワークに送らない（NFR-3）。
- 要件の大部分（F1〜F6 の状態遷移と不変条件、シナリオ）は OS に依存しない規則で、Linux 上で速くテストしたい。いまの devShell は Windows 向けにクロスビルドする（ADR-0002）。
- いまのコードは 1 クレート（`src/main.rs` の試作）である。

## Decision
Cargo workspace にし、次の 3 クレートに分ける。クレートは層を、クレートの中のモジュールは機能（F1〜F6）を表す。

| クレート | 種類 | 依存 | 属性 | 持つもの |
|---|---|---|---|---|
| `jockey-domain` | lib | なし | `#![no_std]` + `alloc`、`#![forbid(unsafe_code)]` | 各機能の型と純粋な規則（`key`・`mouse`・`control`・`appearance`・`grouping`・`privacy`）と共有の土台（`shared`・`display`） |
| `jockey-app` | lib | `jockey-domain` だけ | `#![no_std]` + `alloc`、`#![forbid(unsafe_code)]` | 純粋な `Engine`（`Event` を受けて状態を変え、`Effect` と描画モデル `Frame` を返す）、機能ごとの流れ（`flows`）、設定ファイルの文書の変換（`settings_doc`） |
| `jockey` | bin | `jockey-app`、`windows` | — | Ui と Imperative Shell（メッセージループ、入力、描画、トレイ、設定ウィンドウ、設定ファイルの入出力、二重起動の判定） |

- `jockey` は `jockey-domain` を依存に書かない。Shell が要る domain の型は `jockey-app` が `pub use` で出す。
- できる exe は `jockey` の 1 つだけ。workspace の `default-members` を `jockey` にする。
- 機能どうしが共有する表示列（F1 の項目・F2 のラベル・F5 のまとまりを古い順に並べ、上限 N で押し出す。KEY-R-13、KEY-R-20、MOU-R-15）は F1 の持ち物にせず、`jockey-domain::display` の総称型 `DisplayList<T>` にする。中身の型 `Item`（キー・マウス・まとまり）は `jockey-app` で組み立てる。F1・F2・F5 の domain は互いを知らず、`shared` と `display` にだけ依存する。F2 が F1 から修飾キーを読むこと（KEY-R-10）と受け渡しの順序（Q-MOU-14）は、app の `mouse_flow` が両方を順に呼んで実現する。
- 時刻は関数の引数で渡し、時計の trait は作らない。入力と描画も trait ではなくモジュールの関数の形を境界にする。trait は 0 個から始め、作るときは ADR に理由を書く。
- domain と app は `cargo test -p jockey-domain -p jockey-app --target x86_64-unknown-linux-gnu`（エイリアス `cargo test-core`）で Linux 上でテストする。
- 移行：工程 3 で `src/main.rs` を `crates/jockey/src/` へ移し、ルートの `Cargo.toml` を workspace にする。

## Consequences
- 良い：Domain → App → Ui の向きと「Domain が Win32・ファイル・ネットワーク・時計に触れない」を、コンパイラが守る（依存を書かなければ名前を参照できず、`no_std` なので `std::fs`・`std::net`・`std::thread`・`Instant::now` を書けない）。ARC-VS と NFR-3 を構造で守れる。
- 良い：domain と app のテストは `windows` クレートのビルドも MinGW のリンクもいらず、Linux 上で速く回る。仕様書のシナリオ（SC-GRP-*、APR-SC-*、PRV-SC-* と F1〜F3 のシナリオ）の大部分を `Engine` に `Event` を渡すテストで確かめられる。
- 良い：Shell だけを変えたとき、domain と app は再ビルドされない。
- 悪い：`Cargo.toml` が 4 つ（ルートと 3 クレート）になり、Shell に見せる型を `jockey-app` で `pub use` する手間がある。
- 悪い：domain の中の機能どうしの独立（例：`key` が `mouse` を使わない）はコンパイラでは守れない。import を読む検査のテスト（`jockey-domain/tests/architecture.rs`）で守る（[構成](../architecture/overview.md) の「境界を静的に守る方法」）。
- 悪い：`no_std` では `HashSet` などが使えない。必要な集合は小さい（修飾キーはビットフラグ、押下中のキーは 256 ビットの集合）ので、自前の型で足りる。
- exe の大きさ：`[profile.release]` で `lto = true`、`codegen-units = 1` にすれば 1 クレートのときと変わらない。

## Alternatives
- 1 クレートの中のモジュール（`pub(crate)` と `#[cfg(windows)]`）：ファイルは最も少ないが、Domain から `windows` を使うことも、Ui → Domain の向きに逆らう参照も、コンパイラが止めない。Linux でテストするには全体を `cfg` で分ける必要がある。ARC-VS の要を静的に守れないので採らない。
- 表示列を F1 の `key` に置く（仕様書の初めの形）：F2・F5 が F1 の domain に依存し、機能どうしの独立が崩れる。
- 時計・入力・描画の trait（`Clock`・`InputSource`・`Renderer`）：どれも実装は 1 つで、実行時に差し替える要件がない（ARC-SOLID）。時刻を引数にし、`Engine` が `Effect` と `Frame` を返す形にすれば、テストに偽物はいらない。
- 2 クレート（domain と app を 1 つの `jockey-core` にまとめる）：クレートは 1 つ減るが、「Domain が App を使わない」を import の検査に頼ることになる。クレートを 1 つ増やす費用は小さいので採らない。
- 機能ごとのクレート（約 10 個）：機能どうしの独立までコンパイラで守れるが、R1 の規模ではクレートの数と共有の型の置き場所の管理に見合わない。import の検査で足りなくなったら、その機能だけをクレートに切り出す（3 クレートからは無理なく移れる）。

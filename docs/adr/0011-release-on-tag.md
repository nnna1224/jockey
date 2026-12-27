# ADR-0011 タグの push で GitHub Actions がリリースを作る

## Status
Accepted（2026-12-27）

## Context
- 配る zip（ADR-0002 の追記）は、これまで手元で `tools/package-release.sh` を走らせて作り、手で GitHub Releases に置く前提だった。手順を自動にし、手元の環境に依らずに同じ手順で作りたい（利用者の依頼）。
- GitHub Actions の時間をなるべく使わない（利用者の依頼）。
- 配る exe にビルドした場所のパスを残さない（QAS-3-1。flake の shellHook の `--remap-path-prefix`）。

## Decision
- `.github/workflows/release.yml` を置く。`v*.*.*` のタグの push のときだけ動く。main への push・PR では動かさない。
- 1 つのジョブで、次を順に行う。どれかが失敗すれば、リリースは作らない。
  1. タグと Cargo.toml の `[workspace.package]` の version が同じかを確かめる。
  2. `cargo test-core --locked`、`tools/check-nfr.sh`、`tools/package-release.sh` を、手元と同じ flake の devShell の設定で走らせる。
  3. `gh release create` で、zip と `.sha256` を添えてリリースを公開する。リリースノートは、zip の SHA-256 と、GitHub が作る変更の一覧。
- Actions の時間を減らすため：
  - flake に CI 用の devShell `.#ci` を足し、CI はこれを使う。アイコンを作り直す道具を除き、Rust は `minimal`（rustc・cargo・rust-std だけ。文書・clippy・rustfmt を取ってこない）にする。手元の既定の devShell の中身は変えない。
  - キャッシュ（actions/cache、Nix のストアのキャッシュ）は使わない。違うタグの名前で作られたキャッシュは読めない〔出典 1〕ので、タグの実行で保存しても次のタグでは使えない。使うには main への push でもキャッシュを作る実行が要り、かえって時間を使う。Nix の依存は cache.nixos.org から取れ、rust-overlay の Rust も公式の配布物を取ってきてつなぐだけで、ソースからのビルドはない（2026-12-27 に ci の devShell の依存を cache.nixos.org と照らして確認）。
  - ジョブを分けない。ジョブごとに時間が分単位に切り上げられる〔出典 3〕。
  - `timeout-minutes: 30` で、止まったままの実行が時間を使い続けないようにする。
- 安全のため：
  - 外部の action（`actions/checkout`、`cachix/install-nix-action`）はコミットの SHA で固定する。
  - トークンの権限は既定で無し、このジョブだけ `contents: write`。checkout は認証情報を残さない（`persist-credentials: false`）。

## Consequences
- 良い：タグを付けて push するだけで、テスト・検査を通った zip が公開される。手元の環境（パスなど）が配るものに入らない。
- 悪い：zip には作った時刻が入るので、手元で作った zip と SHA-256 は一致しない。配るものの正は Releases に置かれたものと、そこに書かれた SHA-256。
- 悪い：Nix にトークン（`contents: write`）を渡すので、後の手順（cargo のビルドスクリプトを含む）からも読める。依存はワークスペースと `windows*` のクレートだけで、危険は小さいと判断した。ジョブを分ければ避けられるが、上の切り上げで時間が増える。
- 公開リポジトリでは、標準のランナーの時間は無料〔出典 2〕。それでも上の工夫で 1 回の実行を短くする。

## Alternatives
| 案 | 判断 | 理由 |
|---|---|---|
| main への push でもビルド・テストする | 不採用 | 変更ごとに時間を使う。テストと検査は手元で回しており、タグのときに同じものを回せば、配るものは確かめられる |
| Windows のランナーで MSVC 向けにビルドする | 不採用 | ADR-0002 のクロスビルドと別の作り方になり、手元で作るものと違ってしまう。Windows の標準ランナーは Linux より 1 分あたりの料金が高い（2 コアで $0.010 と $0.006）〔出典 3〕 |
| Cachix などの外部のキャッシュ | 不採用 | 外部のアカウントと秘密の値が要る。ソースからビルドするものがない（Decision）ので、得るものが少ない |
| 下書き（draft）のリリースにして手で公開する | 不採用 | タグを付けること自体を公開の判断とする |
| テスト・検査・zip の作成を 1 つの手順にまとめる | 不採用 | flake の評価が 1 回で済み数秒縮むが、どこで失敗したかがログで分かりにくくなる |

## 出典
2026-12-27 に確認。
1. Dependency caching（Restrictions for accessing a cache）：https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching
2. GitHub Actions billing：https://docs.github.com/en/billing/concepts/product-billing/github-actions
3. Actions runner pricing：https://docs.github.com/en/billing/reference/actions-runner-pricing

# ADR-0007 DPI への対応：アプリのマニフェストで PerMonitorV2 を宣言し exe に埋め込む

## Status
Accepted（2026-12-25。E-DPI-1 が不合格なら、下の代替に切り替える新しい ADR を書き、本 ADR を Superseded にする）

2026-12-26 改訂：NFR-5 の下限を Windows 10 1607 から 1703 に上げたのに合わせ、マニフェストの値を `PerMonitorV2, PerMonitor` から `PerMonitorV2` だけに改め、v1 へのフォールバックの記述・実験 E-DPI-3・未解決の「1607 での設定ウィンドウ」を除いた。

2026-12-26 改訂（対応 OS）：NFR-5 を Windows 11（x64）だけに改めた（[要件の全体像](../requirements/overview.md) の Q-8。Windows 10 は確かめていないため対象外）。Windows 11 ではどの版でも PerMonitorV2 が使えるので、Decision は変えない。下の 1703・1607 の記述は、下限を 1703 に上げた当時の経緯として残す。

2026-12-26 追記：反復 1・2 の実機の確認で E-DPI-1 は合格した（[構成](../architecture/overview.md) の 12 節）。本 ADR のとおり、マニフェストの埋め込みで PerMonitorV2 にする。

## Context
- 要件からの制約：
  - APR-R-8・APR-R-12：距離と文字サイズは表示先モニタの DPI に合わせ、見た目の大きさをモニタによらず同じにする。APR-R-7：表示先のモニタが変わることがある（DPI の違うモニタの間を移る）。
  - MOU-R-16：ダブルクリックの位置のずれは Windows の許容範囲で判定する。押した位置（ADR-0004 の `GetMessagePos`）と許容範囲（`SM_CXDOUBLECLK` / `SM_CYDOUBLECLK`）の単位をそろえる必要がある。
  - ADR-0005：オーバーレイはピクセル単位で位置と大きさを計算し、`UpdateLayeredWindow` に渡す。OS に拡大されるとぼやけ、位置もずれる。
  - NFR-2：exe 1 つ。NFR-5：Windows 11（x64）。
  - OV-R-10：JocKey は自分から管理者の権限を求めない。
- 主な事実：
  - Microsoft はプロセスの既定の DPI 対応をマニフェストで指定するよう勧め、API での指定は「サポートするが勧めない」。API で指定するなら最初の HWND を作る前に呼ぶ必要がある〔MS：Setting the default DPI awareness for a process〕。
  - `<dpiAwareness>` は Windows 10 1607 で導入され、順序付きの一覧を書ける（最初の値が使えない OS では次の値を使う）。1607 以降は `<dpiAwareness>` があれば `<dpiAware>` は無視される〔MS：同上〕。
  - **Per Monitor v2 は Windows 10 1703（Creators Update）で導入され、それより前では使えない**〔MS：DPI_AWARENESS_CONTEXT〕。v2 で増えるのは、子ウィンドウへの DPI 変更の通知、非クライアント領域・メニュー・ダイアログの自動の拡大、コモンコントロールとテーマの改善〔MS：同上〕。
  - NFR-5 の下限は、この事実を受けて 1607 から 1703 に上げた（利用者の決定。1607・1702 のための設定ウィンドウの対策を作らないため）。したがって対象のすべての OS で PerMonitorV2 が使える。その後 NFR-5 は Windows 11 だけになり（Status の改訂）、この下限は意味を持たなくなった。
  - Nix の devShell に `x86_64-w64-mingw32-windres`（GNU Binutils 2.46）がある〔確認：`nix develop` で 2026-12-25〕。リソースとしてリンクし、マニフェストとして効くかは〔未確認〕。

## Decision
1. **マニフェスト**（bin のクレートに置く `jockey.exe.manifest`）に次を書く：
   - `<dpiAwareness>PerMonitorV2</dpiAwareness>`：値は PerMonitorV2 だけを書く。NFR-5 の範囲（Windows 11）ではすべて PerMonitorV2 になるので、v1（`PerMonitor`）を次の候補として並べない。
   - `<requestedExecutionLevel level="asInvoker" uiAccess="false"/>`：自分から昇格しないことを明示する（OV-R-10、ADR-0004 の 5）。
   - コモンコントロール v6 の依存（`Microsoft.Windows.Common-Controls`）は同じマニフェストに入れた（終了の確認のタスクダイアログ〔ADR-0010〕と設定ウィンドウのコントロールの見た目に使う）。
2. **埋め込み**：`.rc` に `1 24 "jockey.exe.manifest"`（ID 1、RT_MANIFEST = 24）を書き、`build.rs` で devShell の `x86_64-w64-mingw32-windres` を呼んでオブジェクトを作り、`cargo:rustc-link-arg` でリンクする。外部のクレート（`embed-resource` など）は、手で呼ぶ方法が通らないときだけ使う（依存を増やさないため）。マニフェストは exe の中に入るので、exe 1 つのまま（NFR-2）。
3. **プログラム側の約束**：
   - 座標・大きさはすべて物理ピクセルで扱う。オーバーレイの文字サイズ・余白・角丸・距離は、表示先モニタの DPI（`GetDpiForMonitor`、または作ったウィンドウの `GetDpiForWindow`）÷ 96 を掛けて求める（APR-R-8・APR-R-12）。Domain・Application には DPI（整数）を値として渡し、÷ 96 の計算は Application で行う。Win32 は呼ばせない。
   - 表示先のモニタや DPI が変わったら（WM_DPICHANGED、WM_DISPLAYCHANGE）、Shell の `system` がモニタの配置と DPI を読み直して `Event::System` で Engine に渡す。オーバーレイは `UpdateLayeredWindow` で大きさを自分で決めるので、WM_DPICHANGED の推奨矩形は使わない。
   - ダブルクリックの許容範囲は物理ピクセルの押した位置と比べる。`SM_CXDOUBLECLK` を DPI に合わせて読む必要があるか（`GetSystemMetricsForDpi`）は E-IN-4 で決める。
4. **代替（API での指定）に切り替える条件**：E-DPI-1 が不合格（devShell の windres と `build.rs` でマニフェストを exe に埋め込めない、または埋め込んでも DPI 対応が効かない）で、`embed-resource` 等を使っても解決しないとき。そのときは `main` の最初（どの HWND・スレッドより前）で `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` を呼ぶ（v1 で呼び直す手順は持たない。NFR-5 の範囲では v2 が使える）。`asInvoker` はマニフェストがなくても既定の動作なので、OV-R-10 は変わらない。

## Consequences
- 良い：
  - 推奨どおりの方法で、プロセスが始まった時点から DPI 対応になる。API の呼び出し順（最初の HWND より前）を守る必要がない。
  - オーバーレイが OS に拡大されず、ぼやけない。位置の計算（APR-R-3〜5）とダブルクリックの判定（MOU-R-16）が物理ピクセルにそろう。
  - 同じマニフェストで、昇格しないこと（OV-R-10）と、設定ウィンドウに要るコモンコントロール v6 を宣言できる。
- 悪い・制約：
  - Windows 10 は NFR-5 の対象外で、確かめない。そのうち 1703 より前の版（1607・1702）では PerMonitorV2 が使えず、DPI 非対応として動いて OS に拡大されぼやける見込み。対策しない。
  - `build.rs` と `.rc`・マニフェストのファイルが増え、ビルドが windres に依存する。
  - Linux 上のテスト（Domain・Application）には影響しない（bin のクレートだけのビルド手順）。

## Alternatives
| 案 | 判断 | 理由 |
|---|---|---|
| `SetProcessDpiAwarenessContext` を起動直後に呼ぶ | 予備 | ビルドは単純だが、Microsoft は勧めていない。最初の HWND より前という順序を守る必要がある。コモンコントロール v6 のためにどのみちマニフェストが要る見込み。上の「切り替える条件」のときに採る |
| マニフェストを exe の外（`jockey.exe.manifest` を並べる） | 不採用 | exe 1 つ（NFR-2）に反する |
| `PerMonitorV2, PerMonitor` と v1 を併記する | 不採用 | v1 が選ばれるのは 1607・1702 だけで、NFR-5 の範囲（当時は 1703 以降、いまは Windows 11）では使われない。併記すると、範囲外の OS のための記述と実験（旧 E-DPI-3）と設定ウィンドウの対策が残る。当初はこの案を採っていたが、NFR-5 の下限を 1703 に上げたので外した |
| `<dpiAware>` だけを書く、または併記する | 不採用 | `true`（System aware）では DPI の違うモニタで OS が拡大してぼやけ、APR-R-8 を満たせない。1607 以降は `<dpiAwareness>` があれば `<dpiAware>` は無視されるので、併記しても NFR-5 の範囲（Windows 11）では効かない |
| DPI 非対応のまま（OS に拡大させる） | 不採用 | 同上。位置と許容範囲の単位もずれる |

## 工程 3 で確かめる実験
| ID | 確かめること | 合格条件 | 落ちたら |
|---|---|---|---|
| E-DPI-1 | 上のマニフェストを `build.rs` + devShell の windres で埋め込んだ exe を作り、`objdump -p`（または Resource Hacker 等）で RT_MANIFEST が入っていることと、Windows 上で `GetAwarenessFromDpiAwarenessContext(GetThreadDpiAwarenessContext())` が Per Monitor（v2 の判定は `AreDpiAwarenessContextsEqual`）になることを確かめる。タスクマネージャーの「DPI 対応」の列が「Per-Monitor (v2)」か | 埋め込まれ、PerMonitorV2 になる | `embed-resource` を試す。それも駄目なら代替（API での指定） |
| E-DPI-2 | 100% / 150% の混在モニタの間で表示先を変え、オーバーレイの文字サイズと余白が DPI に合わせて変わり、ぼやけないか（ADR-0005 の描画で） | ぼやけず、見た目の大きさが同じ | 倍率の読み方（`GetDpiForMonitor` / `GetDpiForWindow`）と読み直しの時機を見直す |
| E-DPI-3（欠番） | 取り下げた。1607 での v1 への切り替えを確かめる実験だったが、NFR-5 の下限を 1703 に上げ、v1 を併記しなくなったので確かめる対象がない。ID は再利用しない | — | — |

## 未解決
1. コモンコントロール v6 の依存をこのマニフェストに入れるか（設定ウィンドウを作るときに決める）。
2. `SM_CXDOUBLECLK` を DPI に合わせて読む必要があるか（E-IN-4）。

## 出典
- Setting the default DPI awareness for a process：https://learn.microsoft.com/en-us/windows/win32/hidpi/setting-the-default-dpi-awareness-for-a-process （2026-12-25 確認。マニフェスト推奨、`<dpiAwareness>` は 1607 から順序付きの一覧、API は最初の HWND の前）
- DPI_AWARENESS_CONTEXT：https://learn.microsoft.com/en-us/windows/win32/hidpi/dpi-awareness-context （2026-12-25 確認。Per Monitor v2 は 1703 から、v2 で増える振る舞い）
- MinGW の windres での埋め込み（`.rc` に `1 24 "jockey.exe.manifest"`。RT_MANIFEST = 24、exe のマニフェストは ID 1）は公式の文書で確かめていない〔未確認 → E-DPI-1〕。windres が devShell にあることは `nix develop` で確かめた（2026-12-25）。

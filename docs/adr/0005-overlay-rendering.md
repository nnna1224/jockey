# ADR-0005 オーバーレイの描画方式：レイヤードウィンドウ 1 枚 + Direct2D / DirectWrite + UpdateLayeredWindow

## Status
Accepted（2026-12-25）

2026-12-26 追記：反復 1・2 の実機の確認で E-RD-1 は合格、E-RD-4 は一部合格（[構成](../architecture/overview.md) の 12 節）。R1 の暫定として、配置の計算（2・4 の `frame::place`）は Shell の `overlay::layout` に置き（測った大きさは f32 で、`no_std` の `jockey-app` では f32 の丸め（`ceil`・`round`）が使えないため）、測定も `overlay::draw` の中で行っている（公開 API は `create` / `draw` / `hide`）。F4（表示先のモニタと隅）を作るときに、配置を整数の計算にして `jockey-app` の `frame::place` へ移し、`measure` を分ける（構成の 14 節）。

2026-12-26 追記（反復 4）：配置を整数（物理ピクセル）の計算にして `jockey-app` へ移した（`Frame::screen(&MonitorLayout)` で表示先と文字の大きさを決め、`Screen::place(&[Size])` が位置を決める）。上の暫定の `overlay::layout` は消した。測定は公開の `measure` に分けず、`overlay::draw(&Frame, &MonitorLayout)` の中で測って切り上げ、`place` に渡す（2・4 の「配置の計算は純粋な側」は保つ。構成の 14.4）。

## Context
- オーバーレイは、キーとマウスの表示項目を画面に重ねるウィンドウ（F1・F2・F4）。
- 要件からの制約：
  - APR-INV-8・APR-R-9：位置調整モード以外はマウス操作を下へ通し、フォーカスを奪わない。位置調整モードの間だけドラッグできる（R2）。
  - OV-R-3・OV-R-4・APR-R-15・APR-R-16：項目ごとに「押下中 → 表示時間 → フェード」。項目ごとに別の不透明度が要る（ウィンドウ全体のアルファでは足りない）。
  - OV-R-5・KEY-R-11：長押しの秒数を小数 1 桁で数え上げる → 押下中の項目があるときだけ定期的に描き直す。
  - NFR-2：常駐中の負担がほとんどない、exe 1 つ（Windows 標準以外の DLL を同梱しない）。
  - NFR-4：フォルダの外へ書かない。NFR-5：Windows 10 1703 以降。
  - OV-R-9・APR-R-17・APR-R-32〜34・APR-INV-12・APR-INV-13：縦と横（R2）。横では項目ごとの枠、間隔、幅に収まらない古い側を描かない → 文字の幅を正確に測れる必要がある。
  - APR-R-3〜5・APR-R-8・APR-R-12：作業領域の隅に固定し反対側へ広がる。距離と文字サイズは表示先モニタの DPI に合わせる（ADR-0007）。
  - APR-R-13・APR-R-14（R2）：フォント、文字色・背景色、文字と背景それぞれの不透明度（背景 0% 可）、角丸 → アンチエイリアスされた文字とアルファ付きの角丸。
  - APR-R-18（R2）：プレビューの見本も同じ経路で描く。KEY-R-13：同時 5 項目まで（描く量は小さい）。
  - OV-R-2・PRV-R-15：表示停止中は何も出さない。
  - KEY-R-2：入力される文字（日本語の配列の記号など）を描く。
  - 録画・配信（overview の関係者）：画面キャプチャに映る必要がある（`WDA_EXCLUDEFROMCAPTURE` は使わない）。
- 主な事実（出典は末尾）：
  - クリック透過が公式に書かれているのは `WS_EX_LAYERED` と `WS_EX_TRANSPARENT` の組み合わせだけ〔MS：Window Features / Layered Windows〕。`WS_EX_NOACTIVATE` は前景にならず、`WS_EX_TOOLWINDOW` はタスクバーと Alt+Tab に出ない〔MS：Extended Window Styles〕。
  - Direct2D の DC レンダーターゲットは `B8G8R8A8_UNORM` + 乗算済みアルファを使え、内部のビットマップに描いてから GDI で DC へ転送する〔MS：Direct2D and GDI Interoperability〕。アルファ付きのターゲットでは文字はグレースケールのアンチエイリアス〔MS：D2D1_TEXT_ANTIALIAS_MODE〕。カラーフォントは Windows 8.1 以降〔MS：D2D1_DRAW_TEXT_OPTIONS〕。
  - `UpdateLayeredWindow` は毎回ウィンドウ全体を更新し、ウィンドウはできるだけ小さくするよう勧められている。位置・大きさ・内容を 1 回の呼び出しで変えられる〔MS：UpdateLayeredWindow〕。
  - DirectComposition の内容を持つリダイレクト面なしのウィンドウは、ウィンドウ全体が一様にヒットテストされる〔MS：MSDN Magazine 2014/06〕。
  - windows クレート 0.101 は raw-dylib でリンクするので、d2d1.dll / dwrite.dll のインポートライブラリは要らない〔確認：windows-link のソース〕。

## Decision
1. **ウィンドウ**：`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` の `WS_POPUP` ウィンドウを 1 枚だけ作り、全項目をそこに描く。表示は `SW_SHOWNOACTIVATE` / `SWP_NOACTIVATE` で行う。`SetWindowDisplayAffinity` は呼ばない（既定の WDA_NONE のまま）。
2. **大きさ**：ウィンドウは作業領域いっぱいではなく、描く項目の外接矩形に合わせる。位置は `frame::place`（`jockey-app`。`arrange` と `resolve_placement`）が決め、`UpdateLayeredWindow` の `pptDst` / `psize` で位置・大きさ・内容を同時に変える。
3. **描画**：メモリ DC に選んだ 32bpp の DIB セクションに、`ID2D1DCRenderTarget`（`BindDC`、`D2D1_RENDER_TARGET_TYPE_SOFTWARE`、`DXGI_FORMAT_B8G8R8A8_UNORM` + `D2D1_ALPHA_MODE_PREMULTIPLIED`）で描き、`UpdateLayeredWindow(..., ULW_ALPHA)`（`BLENDFUNCTION` は `AC_SRC_ALPHA`、全体の定数アルファ 255）で渡す。
   - 文字は DirectWrite（`IDWriteTextLayout`）。文字のアンチエイリアスはグレースケール。カラーフォントは `D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT`。
   - 背景の角丸は `FillRoundedRectangle`。項目ごとの不透明度はブラシの不透明度（または `PushLayer`）で掛ける。
   - ソフトウェア型にする理由（本 ADR の判断）：GPU からの読み戻しを避け、D3D・GPU ドライバを通さないので、ドライバのキャッシュ等によるフォルダ外への書き込みの懸念（NFR-4）と、デバイスロストの処理を減らせる。`EndDraw` が `D2DERR_RECREATE_TARGET` を返したらレンダーターゲットを作り直す。
4. **大きさの測定**：`overlay::measure(&Frame)` が DirectWrite の `GetMetrics` で各項目の大きさを測り、`frame::place` に渡す。描く処理（`overlay::draw`）は Application が決めた位置に描くだけにする（ARC-VS：配置の計算は純粋な側）。
5. **再描画の時機**：描き直すのはフェード中と長押しの秒数を数えている間だけ。間隔は Application の `Engine::next_deadline` が返す時刻で決め、メインスレッドの `SetTimer` で起きる（目安：フェード中 16 ms 前後、長押し中 100 ms）。動く項目がなければ `KillTimer` し、入力が来るまで描かない（NFR-2。ADR-0006）。
6. **表示停止・項目なし**：`Frame.visible == false` または項目が空なら、ウィンドウを `SW_HIDE` にして描かない（OV-R-2、PRV-R-15）。
7. **位置調整モード（APR-R-9、R2）**：その間だけ `WS_EX_TRANSPARENT` を外す。レイヤードウィンドウのヒットテストは形と透明度に基づくので、アルファ 0 でない部分（見本・枠）でドラッグを受ける。
8. **DPI**：描画方式とは独立に、表示先モニタの DPI で文字サイズ・余白・角丸をスケールする（APR-R-8・APR-R-12。ADR-0007）。
9. **境界**：`overlay` モジュールの公開 API は `create` / `measure` / `draw` / `hide` だけとし、Win32 のスタイルと D2D / DirectWrite はその内側に閉じる。描画方式の trait は作らない（実装は 1 つ。ARC-SOLID）。
10. **追加する windows クレートの feature**：`Win32_Graphics_Direct2D`、`Win32_Graphics_Direct2D_Common`、`Win32_Graphics_DirectWrite`、`Win32_Graphics_Dxgi_Common`（フォーマットの定数）の見込み〔未確認〕。正確な一覧は E-RD-1 のビルドで確定する。

## Consequences
- 良い：
  - クリック透過と、フォーカスを奪わないことが公式文書で保証された組み合わせで満たせる（APR-INV-8）。
  - アンチエイリアスされた文字・角丸・項目ごとの不透明度・日本語・カラー絵文字・正確な文字幅を、自作の合成なしで描ける（APR-R-13・APR-R-14・APR-R-33・APR-R-34）。
  - 依存は Windows 標準の d2d1.dll / dwrite.dll だけ（NFR-2）。D3D11・GPU ドライバを通さない。
  - 1 枚なので、項目が消えて詰め直すとき（APR-R-17）も 1 回の更新で原子的に変わる。
  - 何もないときはタイマーも描画も止まる（NFR-2）。
- 悪い・制約：
  - フェード中は毎フレーム、ウィンドウ全体を CPU で描き直して転送する（小さいので許容の見込み。E-RD-4）。
  - ClearType は使えず、文字はグレースケールのアンチエイリアス。
  - 描画はメインスレッドで行うので、メインスレッドが長く詰まると表示（だけ）が遅れる（ADR-0006）。
  - 排他的フルスクリーンのゲームの上には出ない見込み〔未確認〕。方式によらない。
  - 将来、画面全体の演出のような大きな表示を足すと ULW の負担が増える。そのときは DirectComposition を再検討する（本 ADR を Superseded にする）。

## Alternatives
| 案 | 判断 | 理由 |
|---|---|---|
| GDI（32bpp DIB に GDI で描き ULW） | 不採用 | GDI の文字描画はアルファを正しく書かず〔未確認：一般的知見〕、文字・角丸のアルファ合成とアンチエイリアスを自作することになる。カラー絵文字が出ない。APR-R-13・APR-R-14 を満たす手間が大きい |
| DirectComposition + Direct2D（WS_EX_NOREDIRECTIONBITMAP） | 不採用 | ウィンドウ全体が一様にヒットテストされ、クリック透過（APR-INV-8）が成り立つか未確認。D3D11・DXGI・デバイスロストの処理が増え、GPU ドライバのキャッシュ書き込み（NFR-4）の懸念がある。この規模では性能の利点が体感できない見込み。BitBlt 方式のウィンドウキャプチャに映らない可能性 |
| Windows.UI.Composition | 不採用 | DirectComposition と同じヒットテストの問題に加え、WinRT と DispatcherQueue が要り Rust からの扱いが重い |
| 項目ごとにウィンドウを作る | 不採用 | フェードは定数アルファだけで済むが、詰め直し（APR-R-17）で最大 5 枚を別々に動かすことになり、ずれ・ちらつきが出うる〔未確認〕。TOPMOST と Z 順の管理が増える。CPU が問題になった場合だけ再検討する（その場合も `overlay` の公開 API は変えない） |
| ハードウェア型の DC レンダーターゲット | 不採用 | GPU からシステムメモリへの読み戻しが起き、GPU ドライバを通る。小さな描画では利点がない |

## 工程 3 で確かめる実験
| ID | 確かめること | 合格条件 | 落ちたら |
|---|---|---|---|
| E-RD-1 | 上の feature を足して `D2D1CreateFactory` と `DWriteCreateFactory` を呼ぶだけの exe を x86_64-pc-windows-gnu でビルドし、Windows で起動。`objdump -p` で d2d1.dll / dwrite.dll の取り込みを確認し、exe サイズの増分を記録 | ビルド・起動が通る。増分を記録 | リンクの方法を調べ直す。通らなければ GDI 案を再検討する |
| E-RD-2 | 推奨のスタイル一式のウィンドウに、DC レンダーターゲットで角丸背景（不透明度 70%）＋白文字「Ctrl + Shift + S」「あ」「😀」を描いて ULW。明るい背景・暗い背景・動画の上で拡大して見る | 縁ににじみがない（乗算済みアルファが正しい）。日本語とカラー絵文字が出る | 乗算済みアルファの扱い・レンダーターゲットの種類（WIC ビットマップに描く方式）を見直す |
| E-RD-3 | E-RD-2 のウィンドウの上でクリック・ホイール・ドラッグが下のウィンドウに届くか。メモ帳で入力中にフォーカスが移らないか。タスクバー・Alt+Tab に出ないか。`WS_EX_TRANSPARENT` を外したとき不透明な部分だけでドラッグできるか | すべて満たす | スタイルの組み合わせを見直す |
| E-RD-4 | 5 項目を表示し、0.3 秒のフェードを 16 ms、長押しの秒数を 100 ms で更新したときの CPU と作業セット。項目がなくなったらタイマーが止まり、CPU 0% で起床しないか | フェード中・長押し中も CPU がごく小さい（目安 1% 未満）。アイドル時 0% | 描き直す範囲を減らす／項目ごとのウィンドウを再検討する |
| E-RD-5 | OBS の画面キャプチャ、ウィンドウキャプチャ（BitBlt / Windows 10 1903 以降）で映るか。ボーダーレス全画面のゲーム、PowerPoint のスライドショー、全画面動画の上に出るか | 画面キャプチャで映る。映らない組み合わせを一覧にする | 利用者への案内（画面キャプチャを使う）に反映する |
| E-RD-6（任意） | DirectComposition の最小構成で `WS_EX_LAYERED \| WS_EX_TRANSPARENT \| WS_EX_NOREDIRECTIONBITMAP` のウィンドウにクリック透過と表示が両立するか | 結果を記録 | —（将来 DirectComposition を再検討するときの材料） |

## 未解決
1. DC レンダーターゲット + ULW で縁のにじみなく描けるか（E-RD-2）。
2. フェード中・長押し中の CPU と、アイドル時 0% の実測（E-RD-4）。
3. d2d1 / dwrite を gnu ターゲットでリンクできるか、exe サイズの増分（E-RD-1）。
4. OBS のウィンドウキャプチャと、全画面のアプリの上に出るか（E-RD-5）。
5. ソフトウェア型のレンダーターゲットがフォルダの外へ何も書かないか〔未確認〕。
6. 横（R2）で項目が多いときのウィンドウの幅（作業領域の幅まで）での ULW のコスト。

## 出典
Microsoft の公式の文書（2026-12-25 確認）。括弧の中は本 ADR が根拠にした記述の要点。OBS のフォーラムなど公式でない情報は、事実の根拠にしていない。
- Extended Window Styles：https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles （`WS_EX_NOACTIVATE` は前景にならない。`WS_EX_TOOLWINDOW` はタスクバーと Alt+Tab に出ない）
- Window Features（Layered Windows）：https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features （レイヤードウィンドウのヒットテストは形と透明度による。`WS_EX_LAYERED` と `WS_EX_TRANSPARENT` を組み合わせるとマウスの操作が下のウィンドウへ通る）
- UpdateLayeredWindow：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-updatelayeredwindow （毎回ウィンドウ全体を更新するので、ウィンドウはできるだけ小さくする。位置・大きさ・内容を 1 回で変えられる）
- Direct2D and GDI Interoperability Overview：https://learn.microsoft.com/en-us/windows/win32/direct2d/direct2d-and-gdi-interoperation-overview （DC レンダーターゲットは `B8G8R8A8_UNORM` + 乗算済みアルファを使え、内部のビットマップに描いてから GDI で DC へ転送する）
- D2D1_TEXT_ANTIALIAS_MODE：https://learn.microsoft.com/en-us/windows/win32/api/d2d1/ne-d2d1-d2d1_text_antialias_mode （アルファ付きのターゲットではグレースケール）
- D2D1_DRAW_TEXT_OPTIONS：https://learn.microsoft.com/en-us/windows/win32/api/d2d1/ne-d2d1-d2d1_draw_text_options （`ENABLE_COLOR_FONT` は Windows 8.1 以降）
- DirectComposition：https://learn.microsoft.com/en-us/windows/win32/directcomp/directcomposition-portal （Windows 8 で導入。Windows 10 では Windows.UI.Composition を勧める）
- IDCompositionEffectGroup::SetOpacity：https://learn.microsoft.com/en-us/windows/win32/api/dcomp/nf-dcomp-idcompositioneffectgroup-setopacity(float) （DirectComposition 案での項目ごとの不透明度）
- SetWindowDisplayAffinity：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity （既定は `WDA_NONE`。`WDA_EXCLUDEFROMCAPTURE` は Windows 10 2004 以降）
- MSDN Magazine 2014/06「High-Performance Window Layering Using the Windows Composition Engine」：https://learn.microsoft.com/en-us/archive/msdn-magazine/2014/june/windows-with-c-high-performance-window-layering-using-the-windows-composition-engine （レイヤードウィンドウは CPU 側で処理される。`WS_EX_NOREDIRECTIONBITMAP` のウィンドウは全体が一様にヒットテストされる）

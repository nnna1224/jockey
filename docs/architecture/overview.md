# JocKey の構成

JocKey（押したキーとマウス操作を画面に重ねて表示する Windows 向けツール）の構成を決める。要件は [docs/requirements/](../requirements/overview.md) が正で、ここでは要件をどの単位に置き、どう流すかだけを書く。決定の理由と代わりの案は [ADR](#13-adr-の一覧) に書く。

採用した原則（[AGENTS.md](../../AGENTS.md)）：ARC-MM、ARC-HC、ARC-VS、ARC-SOLID、ARC-C4、ARC-ADR。

工程 3 はプロトタイプ型の反復（WF-PROTO）で進めている。反復 1〜3 で 3 クレートの骨組み、F1・F2 の中心、トレイの一時停止・二重起動の判定・終了の確認までを作り、反復 4 で F4 の中心（設定の型・設定ファイルの文書・設定ウィンドウの開閉と保存の流れ・整数の配置）と、Shell の設定ウィンドウ・設定ファイルの読み書き・全モニタの読み取りを作った。この文書は R1 の目標の構成を書く。作ったものの型名・関数名は実装に合わせ、まだ作っていないものは仕様書の「型・関数」に合わせた案（作るときに細部が変わってよい）である。反復ごとの暫定・簡略化と、まだ作っていないものは [14 節](#14-反復ごとの実装の状況と暫定) にまとめる。

## 1. 品質の要求と構成での扱い

| 要求 | 構成での扱い |
|---|---|
| NFR-1 速度 | 入力は Raw Input で受け、システムの入力を同期で待たせない（ADR-0004）。受け取りは専用の入力スレッドで行い、メインスレッドが描画中やメニューの中でも受け取りが止まらない（ADR-0006）。`Engine` は I/O を持たない純粋な処理で、1 イベントの処理は短い |
| NFR-2 軽量 | 何も動いていないときはタイマーを止め、メインスレッドは眠る（`Engine::next_deadline` が `None`。7 節）。マウスの移動だけのイベントは入力スレッドで捨てる（MOU-INV-7）。依存 DLL は Windows 標準だけで、exe は 1 つ（ADR-0002、ADR-0005） |
| NFR-3 安全 | 入力内容を処理して状態に持つのは domain と app だけで、両クレートは `no_std` で、domain は依存なし、app の依存は domain だけなので、ファイルにもネットワークにも触れられない（ADR-0003）。Shell の `input` とキューは入力をメモリ上で渡すだけ。Shell でファイルに触れるのは `settings_file` だけで、書くのは `Settings` だけ（ADR-0008、APR-INV-7。10 節の検査） |
| NFR-4 痕跡を残さない | JocKey が書くのは exe のフォルダの `jockey.ini` と保存中の `jockey.ini.tmp` だけ（ADR-0008）。二重起動の判定は実行中だけのミューテックスとウィンドウで行う（ADR-0009、APP-R-17）。Windows 自身が残す記録は対象外（Q-APP-11 で決定）で、Windows に記録を残させるトースト・バルーン通知は使わない（9 節） |
| NFR-5 対応する OS | Windows 11 の x64（Q-8）。マニフェストで宣言する PerMonitorV2（ADR-0007）と、キーの文字を求める `ToUnicodeEx` の「キーボードの状態を変えない」指定（ADR-0004）は、Windows 11 のどの版でも使える。Windows 10 を拒む処理は持たない |

## 2. C4：Context

```mermaid
flowchart LR
    operator["操作する人<br/>（録画・解説動画の作成者、ライブ配信者、発表者・講師）"]
    viewer["視聴者・聴衆"]
    jockey["JocKey<br/>キー・マウス操作を画面に重ねて表示する"]
    windows["Windows<br/>（入力・ウィンドウ・タスクトレイ）"]
    capture["録画・配信・投影のソフト"]
    folder[("exe と同じフォルダ<br/>jockey.ini")]

    operator -- "キー・マウスを操作する／トレイと設定ウィンドウで操作する" --> windows
    windows -- "入力の通知（観察するだけ）" --> jockey
    jockey -- "オーバーレイ・トレイアイコン・設定ウィンドウ" --> windows
    jockey -- "設定だけを読み書きする（NFR-4）" --> folder
    windows -- "画面" --> capture
    capture -- "映像" --> viewer
```

## 3. C4：Container と Component

### Container

C4 の Container は実行・配置の単位である。JocKey は exe 1 つ（ARC-MM）と、その横の設定ファイルだけからなる。

```mermaid
flowchart TB
    operator["操作する人"]
    subgraph machine["利用者の Windows PC"]
        subgraph exe["jockey.exe（Rust、1 プロセス）"]
            mainth["メインスレッド<br/>メッセージループ・Engine・描画・トレイ・設定ウィンドウ"]
            inputth["入力スレッド<br/>メッセージ専用ウィンドウで WM_INPUT を受ける"]
        end
        file[("jockey.ini<br/>exe と同じフォルダ")]
        os["Windows<br/>Raw Input・Direct2D/DirectWrite・UpdateLayeredWindow・<br/>Shell_NotifyIcon・タスクダイアログ・名前付きミューテックス"]
    end
    operator --> os
    os -- "WM_INPUT（RIDEV_INPUTSINK）" --> inputth
    inputth -- "キューに積む＋メインを起こす" --> mainth
    mainth -- "描画・トレイ・ウィンドウ" --> os
    mainth -- "読み込み（起動時）／保存（保存を押したとき）" --> file
```

### Component

ノード名はクレート名・モジュール名と同じにする。矢印は「呼ぶ・使う」。Shell のモジュールは `jockey-app` が出す型（`Event`・`Frame` など）も使うが、図には呼び出しだけを描く。domain の機能どうしに矢印はない（10 節の検査で守る）。R2・R3 のモジュールは名前に添えて示す。R1 で作るがまだ作っていないモジュールには「未」を添える（14 節）。Shell の共通の部品（`window`・`failure`）を使う矢印は、図が読めなくなるので描かず、下に書く。`jockey-app` の `event`（`Event`・`Effect` などの型だけ）も図に描かない。

```mermaid
flowchart TB
    subgraph shell["jockey（bin。Ui と Shell。windows に依存）"]
        main["main"]
        event_loop["event_loop<br/>（流れだけ）"]
        instance["instance"]
        input["input<br/>（入力スレッド）"]
        overlay["overlay"]
        tray["tray"]
        settings_window["settings_window"]
        exit_confirm["exit_confirm"]
        settings_file["settings_file"]
        system["system"]
        clock["clock"]
        hotkey["hotkey（R3）"]
        focus["focus（R3）"]
        window["window・failure<br/>（共通の部品）"]
    end
    subgraph app["jockey-app（no_std・純粋）"]
        engine["engine<br/>Engine（流れだけ）"]
        flows["flows<br/>key / mouse / control / stop / settings / privacy（R3）"]
        item["item"]
        frame["frame"]
        settings_doc["settings_doc"]
    end
    subgraph domain["jockey-domain（no_std・純粋・依存なし）"]
        key["key（F1）"]
        mouse["mouse（F2）"]
        control["control（F3）"]
        appearance["appearance（F4）"]
        grouping["grouping（F5、R2）"]
        privacy["privacy（F6、R3）"]
        display["display"]
        shared["shared"]
    end

    main --> instance & event_loop
    event_loop --> instance & input & overlay & tray & settings_window & exit_confirm & settings_file & system & clock & hotkey & focus
    input --> clock
    event_loop --> engine
    engine --> flows & frame
    engine -.->|"Loaded の型だけ"| settings_doc
    flows --> item & settings_doc
    flows --> key & mouse & control & appearance & grouping & privacy & display & shared
    item --> key & mouse & grouping & shared
    frame --> item & appearance & display & shared
    settings_doc --> appearance & grouping & privacy
    key & mouse & grouping & privacy --> shared
    display --> shared
```

- `window`（ウィンドウのクラスの登録と作成）は `event_loop`・`input`・`overlay`・`tray` が、`failure`（起動できない失敗に手順の名前を付ける）は `main`・`event_loop` が使う。どちらも状態を持たず、ほかの Shell のモジュールを呼ばない。
- `input` → `clock`：入力の時刻を `now` と同じ時計に載せる（`clock::from_message_time`。ADR-0006 の 8）。
- `overlay` は `system` を呼ばない。`event_loop` が `system::snapshot` の `MonitorLayout` を `overlay::draw` に渡し、配置は `jockey-app` の `Screen::place` が決める（ADR-0005 の 4）。
- `engine` → `settings_doc` は `Engine::new` の引数の型（`Loaded`）だけで、文書の変換は呼ばない。
- `engine` → `item` の矢印はない（`engine` は `flows` の状態と `frame` を通して表示列を扱う）。`frame` は `item` の表記を使い、`flows` は `item` を表示列に入れる。

## 4. ディレクトリとクレート・モジュール

「（未）」は R1 で作るがまだ作っていないもの（14 節）。

```
jockey/
├─ Cargo.toml                 # [workspace]。default-members = ["crates/jockey"]、[workspace.lints]、
│                             # [profile.release] lto = true, codegen-units = 1
├─ clippy.toml                # disallowed-methods / disallowed-types（10 節）
├─ .cargo/config.toml         # alias test-core（domain と app を Linux 向けにテスト）
├─ flake.nix                  # ADR-0002（zip を作るツールと、アイコンを作り直すツールも入れる）。CI 用の devShell .#ci（ADR-0011）
├─ .github/workflows/release.yml  # タグの push でテスト・検査・zip の作成・リリースの公開（ADR-0011）
├─ assets/icon/               # jockey.svg（図柄）、jockey.ico・jockey-paused.ico（生成物もリポジトリに入れる）、
│                             # jockey-logo.svg（文字入り）、source/（受け取った元の SVG）
├─ tools/make-icons.sh        # jockey.svg から 2 つの .ico を作り直す（ビルドには要らない）
├─ tools/package-release.sh   # 配る zip と SHA-256 を作る（中身は README のダウンロード）
├─ THIRD-PARTY-NOTICES.txt    # exe に静的に含まれる第三者のソフトウェアの著作権の表示とライセンス（zip に入れる）
├─ docs/requirements/  docs/architecture/  docs/adr/
└─ crates/
   ├─ jockey-domain/          # lib。#![no_std] + alloc、#![forbid(unsafe_code)]。依存なし
   │  ├─ src/lib.rs           # pub mod shared, display, key, mouse, control, appearance（R2 で grouping、R3 で privacy を足す）
   │  ├─ src/shared.rs        # 時刻、修飾キー、長押しの秒数、表示停止
   │  ├─ src/display.rs       # 表示列 DisplayList<T>
   │  ├─ src/key.rs           # F1
   │  ├─ src/mouse.rs         # F2
   │  ├─ src/control.rs       # F3（一時停止と、設定ウィンドウの開閉 SettingsWindow<D>）
   │  ├─ src/appearance.rs    # F4（設定の型、表示先のモニタ、整数の配置 arrange・resolve_placement）
   │  ├─ src/grouping.rs      # F5（R2）
   │  ├─ src/privacy.rs       # F6（R3）
   │  └─ tests/architecture.rs   # 機能どうしの import の検査（10 節）
   ├─ jockey-app/             # lib。#![no_std] + alloc、#![forbid(unsafe_code)]。依存：jockey-domain
   │  ├─ src/lib.rs           # 公開の窓口（5.2 節）
   │  ├─ src/engine.rs        # 束ねる上位：Event を flows へ振り分け、Effect を集めるだけ
   │  ├─ src/event.rs         # Event・Effect・UiCommand・Notice・SaveFailed・SystemInfo
   │  ├─ src/flows/           # mod.rs（Engine の状態 State）、key_flow, mouse_flow, control_flow, stop_flow、
   │  │                       # settings_flow、privacy_flow（R3）
   │  ├─ src/item.rs          # 表示列の中身 enum Item
   │  ├─ src/frame.rs         # 描画モデル Frame と次の期限、表示先での大きさと配置 Screen::place
   │  ├─ src/settings_doc.rs  # 設定ファイルの文書 ⇔ Settings（ADR-0008。pub mod）
   │  └─ tests/               # architecture.rs（engine と flows の import の検査）と、仕様書のシナリオのテスト
   │                          # （appearance.rs は F4 の R1 と設定ファイルの文書）
   └─ jockey/                 # bin（exe 1 つ）。依存：jockey-app、windows
      ├─ build.rs  jockey.rc  jockey.exe.manifest   # マニフェスト・アイコン・版の情報（VERSIONINFO。番号は Cargo.toml の version）の埋め込み（ADR-0007。Common Controls 6 は ADR-0010）。
      │                                          # アイコン ID 1 は exe と表示中のトレイ、2 は一時停止中のトレイ
      └─ src/
         ├─ main.rs           # #![windows_subsystem = "windows"]。instance と event_loop を呼び、起動できなければ知らせるだけ
         ├─ event_loop.rs     # 束ねる上位：メインのウィンドウ、メッセージループ、キューの取り出し、Engine の呼び出し、
         │                    # Effect の実行、タイマー
         ├─ instance.rs       # 二重起動の判定と知らせ（ADR-0009）
         ├─ input/            # mod.rs（キューと InputGuard）、thread.rs（入力スレッド）、keys.rs・mouse.rs（純粋な変換）
         │                    # （ADR-0004、ADR-0006）
         ├─ overlay/          # mod.rs（レイヤードウィンドウと Direct2D/DirectWrite の描画。ADR-0005）
         ├─ tray.rs           # F3 のトレイアイコンとメニュー
         ├─ settings_window/  # mod.rs（F3 の枠：開閉・一時停止・終了・閉じる・知らせの欄）、appearance_section.rs、
         │                    # notice.rs（知らせの文と、閉じているときのメッセージボックス）、grouping_section（R2）、
         │                    # privacy_section（R3）
         ├─ exit_confirm.rs   # F3 の終了の確認（モーダルのタスクダイアログ。APP-R-16、ADR-0010）
         ├─ settings_file.rs  # jockey.ini の読み書き（ADR-0008）
         ├─ hotkey.rs         # F6 のホットキー（R3）
         ├─ focus.rs          # F6 のパスワード欄・前面アプリの検出（R3）
         ├─ system.rs         # モニタの一覧 MonitorLayout（作業領域と DPI。ADR-0007）、ダブルクリックの判定値
         ├─ clock.rs          # 今の時刻 Millis（入力のイベント時刻と同じ時計）
         ├─ window.rs         # 共通の部品：ウィンドウのクラスの登録と作成
         └─ failure.rs        # 共通の部品：起動できない失敗に手順の名前を付ける（APP-R-3）
```

- 機能のモジュール（`key` など）は 1 ファイルで始め、モジュールの外に出すのは `pub` の項目だけにする。大きくなってファイルを分けるときはディレクトリにし、中のファイルを非公開にして `mod.rs` の `pub use` だけを窓口にする（ARC-MM、ARC-VS の「公開 API 1 つ」）。
- R2・R3 のモジュール（`grouping`・`privacy`・`hotkey`・`focus` と設定ウィンドウの節）は、そのリリースで作る。R1 では置かない。

各モジュールが持つ要件：

| 機能 | domain | app | Shell |
|---|---|---|---|
| 共有 | `shared`、`display` | `engine`、`item`、`frame`、`flows::stop_flow`（表示停止に入る・抜ける） | `event_loop`、`clock`、`system`、`window`、`failure` |
| F1 キー表示 | `key` | `flows::key_flow` | `input`、`overlay` |
| F2 マウス表示 | `mouse` | `flows::mouse_flow` | `input`、`overlay` |
| F3 アプリ操作 | `control` | `flows::control_flow` | `tray`、`settings_window`、`exit_confirm`、`instance` |
| F4 見た目と位置 | `appearance` | `settings_doc`、`flows::settings_flow`、`frame` | `settings_window::appearance_section`、`settings_file`、`overlay` |
| F5 まとめ（R2） | `grouping` | `flows::key_flow` の中で F1 の結果を受ける | `settings_window::grouping_section` |
| F6 非表示（R3） | `privacy` | `flows::privacy_flow` | `hotkey`、`focus`、`settings_window::privacy_section` |

## 5. 公開 API

### 5.1 jockey-domain

各機能はモジュールの `pub` の項目だけを公開する（4 節）。「要件」の列は仕様書の型・関数と、守るルール・不変条件の ID。作った機能（`shared`・`display`・`key`・`mouse`・`control`・`appearance` の R1 の部分）は実装の形で、まだ作っていない機能は案の形で書く。domain の関数は時刻を引数で受け取り、入力のイベントの値は時刻を持たない（時刻は `Engine::handle` の `now` で渡る。5.2 節）。

| モジュール | 公開するもの（関数の形） | 要件 |
|---|---|---|
| `shared` | `Millis`（単調に増える ms。Shell が OS の時刻から作る）、`Span` | OV-R-3, OV-R-5 |
| | `Modifier`、`ModifierSet` | F1 の `Modifier`・`ModifierSet`。KEY-INV-2、KEY-R-19 |
| | `HoldSeconds`（`text()` が「1.2秒」の表記）、`hold_seconds(pressed_at, released_at: Option<Millis>, now, threshold: Span) -> Option<HoldSeconds>`、`next_hold_change(pressed_at, now, threshold) -> Millis`（秒数の表記が次に変わる時刻。7 節） | F1 の `hold_seconds`、F5 の `hold_seconds`。OV-R-5, KEY-R-11, KEY-INV-15, GRP-R-10, GRP-INV-10, Q-6 |
| | `StopState::new(paused)`（R3 で非表示を足す）、`is_stopped(self) -> bool`、`transition(old, new) -> StopTransition`（`Enter` ｜ `Leave` ｜ `Unchanged`） | OV-R-1, OV-R-2, OV-R-7, APP-INV-3, PRV-INV-4, PRV-INV-6, Q-3 |
| `display` | `DisplayList<T>`：`new(capacity: NonZeroUsize, Timing)`、`push_held(T, now)`・`push_released(T, now)`（消え終えた項目を除いてから、上限なら最も古い項目を押し出して足す）、`release_held(now, is_target)`、`replace_held(is_target, T)`、`remove_held(is_target)`、`remove_newest_held(is_target)`（同時押しのまとめる先を消す）、`held() -> impl Iterator<Item = &T>`（押下中の項目を古い順に）、`rehold_newest(is_target, T, now) -> Option<T>`（当たる最も新しい項目を置き換えて押下中に戻す。なければ `T` を返す）、`prune(now)`、`clear()`、`visible(now) -> impl Iterator<Item = Visible { item, opacity, released_at }>`、`next_deadline(now) -> Option<Millis>`。`Timing::new(display, fade)`。項目は ID ではなく、項目を選ぶ関数（`is_target`）で指す。上限は実行時の値 | F1 の `DisplayList`・`push`・`apply`・`tick`、F2 の `LabelPhase`。OV-R-3, KEY-R-3, KEY-R-12, KEY-R-13, KEY-R-20, KEY-R-21, KEY-R-22, KEY-INV-1, KEY-INV-10, KEY-INV-17, MOU-R-4, MOU-R-14, MOU-R-15, MOU-INV-8, MOU-INV-10, Q-APR-9 |
| `key`（F1） | `Key`、`MainKey`、`NamedKey`、`FunctionKey`、`Side`。`KeyEvent::down(key, plain: Option<char>, shifted: Option<char>)`・`KeyEvent::up(key)`（`plain`・`shifted` は押した瞬間の配列・Caps Lock で、Shift なし・ありで入力される文字。Shell の `input` が求め、どちらを使うかは項目の修飾キーで `key` が選ぶ。同時押しのまとめと残ったキーの項目で Shift の有無が押した後に変わるため）。`PressedKeys`（OS 上で押されているキーの一覧） | F1 の `Key`・`KeyEvent`・`KeyboardLayout`・`CapsLock`。KEY-R-2, KEY-R-4, KEY-INV-16 |
| | `KeyState`（修飾キーの追跡・押下中の通常キー〔押した順〕・`SuppressedKeys`・`LeftoverWait` を持つ）：`recognize(&mut self, KeyEvent, now, &Shown) -> Option<KeyAction>`、`settle_leftover(&mut self, now, threshold) -> Option<KeyAction>`（待ちの起点からしきい値が経っていれば残ったキーの `Add`）、`leftover_deadline(&self, threshold) -> Option<Millis>`、`on_mouse(&mut self) -> bool`（修飾キー単独の項目を消すべきか。修飾キーを伴えば残ったキーの待ちをやめる）、`held_modifiers(&self) -> ModifierSet`、`resync(&mut self, &PressedKeys) -> Vec<KeyAction>`（離したとみなしたキーの離し。待ちはやめる）、`stop(&mut self)`。`Shown::new(held, merge_target)`（`key_flow` が表示列から作る、押下中の F1 の項目と `merge_target` の結果。`key` は `display` に依存しないため） | F1 の `recognize`・`settle_leftover`・`on_mouse`・`held_modifiers`・`resync`・`stop`・`LeftoverWait`。KEY-R-2, KEY-R-4〜KEY-R-12, KEY-R-15, KEY-R-18, KEY-R-19, KEY-R-21〜KEY-R-23, KEY-INV-3, KEY-INV-5〜KEY-INV-9, KEY-INV-11, KEY-INV-14, KEY-INV-18〜KEY-INV-21 |
| | `KeyStroke`（`is_modifier_only`。内部は `Combo` ｜ `ModifierOnly` ｜ `Char` ｜ `Chord`）、`KeyAction`（`Add(KeyStroke, 起点)` ｜ `Replace` ｜ `Merge` ｜ `Release(Released)` ｜ `ReleaseModifierOnly` ｜ `Tap`）、`Released::ends(&KeyStroke) -> bool`（離したキーを含む、通常キーを含む項目か）、`label(&KeyStroke, Option<HoldSeconds>) -> String` | F1 の `KeyStroke`・`KeyAction`・`label`。KEY-R-1, KEY-R-14, KEY-R-21〜KEY-R-23, KEY-INV-4, KEY-INV-19, KEY-INV-21 |
| `mouse`（F2） | `MouseState`（押下を受け取ったボタンと、ダブルクリックの 1 回目の記録 `PendingClick`）：`apply(&mut self, MouseInput, ModifierSet, DoubleClickSpec, at) -> Option<MouseAction>`（`Press` ｜ `Double` ｜ `Turn` ｜ `Release`）、`resync(&mut self, &PressedButtons) -> Vec<MouseButton>`（離したとみなしたボタン）、`forget_click(&mut self)`（取りこぼしたときに 1 回目の記録を捨てる）、`stop(&mut self)`。押し出されたラベルの扱いは、`Double` を表示列の `rehold_newest` に渡し、なければ足すことで実現する | F2 の `apply`・`push_out`・`MouseDisplayState`。MOU-R-2, MOU-R-5, MOU-R-6, MOU-R-10, MOU-R-11, MOU-R-13, MOU-R-15, MOU-R-16, MOU-INV-1〜MOU-INV-3, MOU-INV-6, MOU-INV-9, MOU-INV-11, MOU-INV-12 |
| | `MouseInput`、`MouseButton`、`WheelDirection`、`Point`、`DoubleClickSpec`、`PressedButtons`、`MouseLabel`、`label_text(&MouseLabel) -> String`。ダブルクリックにまとめるボタンは内部の `DoubleButton`（左・右・中）で、X1・X2 はまとめない（Q-MOU-13 の暫定） | F2 の型と `label_text`。MOU-R-1, MOU-R-12, MOU-R-16 |
| `control`（F3） | `AppState`：`toggle_pause(&mut self)`、`set_paused(&mut self, bool)`、`is_paused(&self) -> bool`。`SettingsWindow`（設定ウィンドウ状態。開いているかだけを持つ。値は変えた時点で効かせて保存するので、編集中の値は持たない。Q-APR-6）：`open(&mut self) -> Opening`（`Created` ｜ `Focused`）、`close(&mut self) -> bool`、`is_open()`。終了の確認の状態は持たない（Shell の `exit_confirm`。ADR-0010） | F3 の `一時停止する`・`再開する`・`表示停止かを返す`・`設定ウィンドウを開く`・`設定ウィンドウを閉じる`。APP-R-4〜APP-R-10, APP-INV-3〜APP-INV-5, APP-INV-7, APP-INV-15, APR-INV-6 |
| `appearance`（F4） | 反復 4（R1 の 3 項目）：`AppearanceSettings { monitor: MonitorRef, anchor: Anchor, text_size: TextSize }`（`Default` が既定値：主モニタ・右下・24 pt。APR-R-21 の `reset_to_default`）。`Anchor`（4 隅）。`TextSize`：`new(pt) -> Option`（範囲 8〜96 の外は作れない）、`from_input(&str, previous) -> TextSize`（整数なら端で止め、それ以外は直前の値。設定ウィンドウの欄）、`pt()`、`MIN`・`MAX`。`MonitorRef`（`Primary` ｜ `Monitor(MonitorId)`）、`MonitorId::new(&str) -> Option`（空でなく、前後に空白がなく、制御文字を含まず、主モニタの指定の値 `PRIMARY_VALUE`〔"primary"〕でない。設定ファイルの 1 行に読み戻せる）。`Monitor { id, work_area: Rect, dpi: NonZeroU32 }`、`MonitorLayout::new(primary, others)`・`monitors()`・`target(&MonitorRef) -> Target { monitor, substituted }`（指定がなければ主モニタ）。`Size`・`Rect`（`x`・`y` と符号なしの `Size`。`from_edges`・`right`・`bottom`）。R2 で `Offset`・`Layout`・`HoldStyle`・`HoldThreshold`・見た目の型と `validate_*` を足す | F4 の型と `validate`・`reset_to_default`。APR-R-1, APR-R-2, APR-R-6, APR-R-7, APR-R-21, APR-INV-1, APR-INV-2 |
| | `arrange(Anchor, &[Size], gap, bound: Size) -> Arranged { size, boxes, skipped }`（縦：古い順に上から下へ積み、左右は隅の側に揃える。新しい項目から積んで、幅か高さが `bound`〔作業領域の大きさ〕に収まらない項目とそれより古い項目は描かず、最も新しい項目は必ず描く。最も新しい項目だけで収まらないときはその 1 項目だけ〔APR-R-35〕）、`resolve_placement(Anchor, offset, work_area: Rect, Size) -> Rect`（隅から内側へ置き、はみ出せば寄せる）。どちらも整数の物理ピクセル。R2 で横、`placement_from_drag`、`opacity_at` を足す | F4 の `arrange`・`resolve_placement`。APR-R-3〜APR-R-5, APR-R-17, APR-R-32, APR-INV-3, APR-INV-13 |
| `grouping`（F5、R2） | `Grouper`（`GrouperState`）：`feed(&mut self, KeyInput) -> Vec<ConfirmedGroup>`、`tick(&mut self, now, is_held) -> Vec<ConfirmedGroup>`、`set_enabled(&mut self, GroupingSetting) -> Vec<ConfirmedGroup>`、`enter_stop()`、`leave_stop()`。`KeyInput`、`Group`、`ConfirmedGroup`、`GroupingSetting`、`render(&Group, Option<HoldSeconds>) -> String` | F5 の `feed`・`tick`・`set_enabled`・`enter_stop`/`leave_stop`・`render`・`classify`（内部）。`display_start` は表示列の `Held` と `release` で、`discard` は値の破棄で実現する。GRP-R-1〜GRP-R-18, GRP-INV-1〜GRP-INV-7, GRP-INV-10〜GRP-INV-13 |
| `privacy`（F6、R3） | `HiddenState`：`toggle_manual()`、`on_focus(FocusInfo, &AutoDetect)`、`set_auto_detect(AutoDetect, FocusInfo)`、`is_shown() -> bool`。`Hotkey`、`HotkeyRegistration`、`is_hotkey(&KeyEvent, &Hotkey) -> bool`、`PrivacySettings` | F6 の `手動を切り替える`・`フォーカス変化を反映する`・`自動検出を切り替える`・`表示中か`・`ホットキーか判定する`。PRV-INV-1, PRV-INV-5, PRV-INV-7, PRV-INV-9 |

### 5.2 jockey-app

Shell から見える唯一の窓口。Shell が要る domain の型（`KeyEvent`・`MouseInput`・`PressedKeys`・`PressedButtons`・`Millis`・`DoubleClickSpec`、F4 の `AppearanceSettings`・`Anchor`・`TextSize`・`MonitorRef`・`MonitorId`・`Monitor`・`MonitorLayout`・`Target`・`Size`・`Rect`）は、ここが `pub use` で出す。「（未）」は R1 で作るがまだ作っていないもの（14 節）。

| 公開するもの（関数の形） | 要件 |
|---|---|
| `Engine::new(Loaded, now) -> (Engine, Vec<Effect>)`：`settings_doc::load` の結果の設定を効かせ（`EffectiveSettings`）、常に表示中で始まる。押下の取り直し待ち（`ResyncState::Awaiting { since: now }`。下の `stop_flow`）で始まり、初期の `Effect` の列として `RequestPressedSnapshot` を返す。設定ファイルが壊れていたら `Notify(Notice::SettingsBroken)` も返す（値の誤りの `Warning::Invalid` は知らせない。APR-R-24）。`Settings` でなく `Loaded` を受け取るのは、壊れていたことの知らせを `Effect` で出すため。R3 では F6 の手動非表示はオフで始まり、`RegisterHotkey(Hotkey)`（既定または保存済みのホットキー）も返す。`SystemInfo` は受け取らず、起動の順序（8 節）で最初に `Event::System` として渡す | APP-R-2, APP-INV-15, APR-R-22, APR-R-23, PRV-R-24, PRV-R-26, OV-R-7, KEY-R-18, MOU-R-13 |
| `Engine::handle(&mut self, Event, now) -> Vec<Effect>`：状態を変える唯一の入口。I/O をしない。`now` は、キューを通る入力（`Key`・`Mouse`・`Pressed`）ではキューの 1 件の時刻（入力のイベント時刻、一覧を作った時刻。ADR-0006 の 8）、それ以外は `clock::now()` | 各機能のルール。下の振り分け |
| `Engine::frame(&self, now) -> Frame`：描画モデル。`Frame { items: Vec<ItemView { text, opacity }> }`（古い順）と、いま効いている `AppearanceSettings`（非公開。`screen` で使う）。`text` は秒数を含む表記（`label`・`label_text`、R2 で `render` の結果）。表示停止中は `items` が空。R2 で並べ方と見た目（`layout`・`style`）を足す | OV-R-1, OV-R-2, OV-R-9, APR-R-15, APR-R-16, APR-R-18, APR-R-28, APR-INV-2, APR-INV-10, APP-INV-6, PRV-R-15 |
| `Engine::next_deadline(&self, now) -> Option<Millis>`：次に状態か見た目が変わる時刻。何も動かないときは `None`。`Tick` の後は今より後の時刻か `None` だが、それ以外のイベントの後は今以前の時刻を返すことがあり、Shell はタイマーの待ちを 1 ms 以上に丸める | NFR-2, APR-R-16（7 節） |
| `Engine::is_paused(&self) -> bool`：一時停止中か。Shell がトレイの見た目とメニューのチェック、設定ウィンドウの一時停止のチェックを決めるのに使う（`event_loop` が `Event::Ui` を渡すたびに読んで合わせる。`Effect::SetTray` は作らない。14.4 節） | APP-R-8, APP-INV-4 |
| `Event`：`Key(KeyEvent)`、`Mouse(MouseInput)`、`Pressed { keys: PressedKeys, buttons: PressedButtons }`（`Effect::RequestPressedSnapshot` に応えて入力スレッドが作った一覧。時刻は `handle` の `now`）、`InputLost`（キューのあふれ・一覧の依頼の失敗で入力を取りこぼした。ADR-0006 の 5）、`Ui(UiCommand)`、`SaveDone(Result<(), SaveFailed>)`（`Effect::WriteSettings` の結果）、`System(SystemInfo)`（`double_click: DoubleClickSpec` だけ。R2 の位置調整で `MonitorLayout` を足す）、`Tick`。`UiCommand`：`TogglePause`（トレイメニューの「一時停止」）、`SetPaused(bool)`（設定ウィンドウの一時停止のオン・オフ。今と同じ状態なら何も変えない）、`OpenSettings`（トレイの「設定」と二重起動の知らせの両方。入口で振る舞いが変わらないので分けない）、`CloseSettings`（「閉じる」・Esc・閉じるボタン）、`EditSettings(Settings)`（設定ウィンドウで値を変えた。文字サイズは確定したとき。すぐ効かせて保存する。Q-APR-6）。R3 で `Hotkey`、`HotkeyRegistered(Result)`、`Focus(FocusInfo)` を足す | APP-R-4, APP-R-9, APP-R-10, APR-R-18〜APR-R-20 |
| `Effect`：`Redraw`、`RequestPressedSnapshot`、`OpenSettings(Settings)`（設定ウィンドウを作り、この値〔いま効いている設定〕を欄に出す）、`FocusSettings`（開いている設定ウィンドウを前面に出す）、`CloseSettings`（設定ウィンドウを閉じる）、`WriteSettings(String)`（この文書を `jockey.ini` に書き、結果を `Event::SaveDone` で返す）、`Notify(Notice)`（`SettingsBroken` ｜ `SaveFailed`。知らせ方は Shell が決める。9 節）。終了の確認の開閉と `Quit` は持たない（ADR-0010）。R3 で `RegisterHotkey(Hotkey)` を足す | APP-R-4, APP-R-9, APP-R-10, APP-R-17, APR-R-19, APR-R-20, APR-R-23 |
| `Frame::screen(&self, &MonitorLayout) -> Screen`：表示先のモニタ（`MonitorLayout::target`。指定がなければ主モニタ）と、そのモニタでの大きさ。`Screen::font_size() -> f32`（DirectWrite の文字の大きさ。pt × DPI ÷ 72）、`Screen::corner_radius() -> u32`、`Screen::place(&[Size]) -> Placed`：描画が測った各項目の文字の大きさ（物理ピクセルに切り上げた整数。`Frame::items` と同じ順）に余白を足し、`arrange` と `resolve_placement` で窓と各項目の位置を決める。`Placed { window: Rect, items: Vec<PlacedItem { index, area, text }> }`（`area` は背景の範囲、`text` は文字の範囲で、どちらも窓の左上が原点。`index` は `Frame::items` の位置で、収まらない古い項目は飛ぶ）。R1 の固定値：隅からの距離 24 DIP（DPI だけで拡大）、余白 12×6・角丸 8・項目の間隔 8 DIP（24 pt のときの値で、文字サイズの比率でも拡大）。整数の計算で四捨五入する | APR-R-3〜APR-R-8, APR-R-12, APR-R-17, APR-R-32, APR-INV-3, APR-INV-13 |
| `settings_doc`（`pub mod`）：`Settings { appearance: AppearanceSettings }`（R2 で `GroupingSetting`、R3 で `PrivacySettings`）、`load(Option<&[u8]>) -> Loaded { settings, warnings: Vec<Warning> }`（`None` はファイルがない。`Warning::Broken` ｜ `Invalid(Field)`）。`serialize(&Settings) -> String` は crate の中だけ（`settings_flow` が `WriteSettings` に使う）。項目の名前と値の書き方は `settings_doc.rs` の冒頭 | F4 の `load_settings`・`save_settings` の中身。APR-R-22〜APR-R-26, APR-R-31, APR-INV-2, APR-INV-7, APP-R-2（ADR-0008） |

`Engine::handle` の振り分け（`engine.rs` は振り分けと `Effect` を集めることだけをする。ARC-HC）。`engine` が呼ぶのは下の流れ（`flows`）と、描画のための `frame` だけで、domain の機能を直接呼ばない（10 節の検査）：

| Event | 呼ぶ流れ | 流れがすること |
|---|---|---|
| `Key` | `key_flow`（R3 では先に `privacy_flow`） | R3 では `privacy_flow` がホットキーに当たる入力かを `privacy::is_hotkey` で調べ、当たれば捨てると返し、`engine` は `key_flow` を呼ばない（PRV-INV-5）。`key_flow` は、表示停止中は捨てる（OV-R-2）。押下の取り直し待ち（`ResyncState::Awaiting`）の間は、押下（オートリピートを含む）も離しも捨て、`key::recognize` を呼ばない（OV-R-7、KEY-R-18。下の `Pressed` と `stop_flow`）。それ以外は、先に `key::settle_leftover` で時間の経った残ったキーの項目を足し（KEY-R-22）、表示列の押下中の F1 の項目と、通常キーを含む長押し中の項目のうち最も新しいもの（`merge_target`。KEY-R-21、Q-KEY-18 の暫定）を `Shown` にして `key::recognize` に渡し、その `KeyAction` を表示列に反映する（`Merge` はまとめる先を `remove_newest_held` で消してから足す。`Tap` は押下中の修飾キー単独の項目を消してから、離した後の項目として `push_released` で足す。KEY-R-23）。長押しのしきい値は `item::HOLD_THRESHOLD` の 1 か所に置き、秒数・まとめ・残ったキーに使う（Q-KEY-19 の暫定）。R2 でまとめが有効なら `grouping::feed` の確定結果を表示列に渡す（分岐はここ 1 か所） |
| `Mouse` | `mouse_flow` | 表示停止中は捨てる（OV-R-2）。押下の取り直し待ちの間は、ボタンの押下も離しも捨て、`mouse::apply` を呼ばない（OV-R-7、MOU-R-13）。ホイールは押し続けるものではないので通す。それ以外は `key::on_mouse` で修飾キー単独の項目を消してから（KEY-R-10）、`key::held_modifiers` を添えて `mouse::apply` を呼び、表示列に反映する（Q-MOU-14）。ダブルクリック（`MouseAction::Double`）は表示列の `rehold_newest` で 1 回目のラベルを同じ位置で置き換え、押し出されてもうなければ足す（MOU-R-15、MOU-R-16、MOU-INV-11） |
| `Pressed` | `stop_flow`、続けて `key_flow`・`mouse_flow` | 起動・表示停止の解除・取りこぼしのときの押下の取り直し（OV-R-7、KEY-R-18、MOU-R-13。ADR-0006）。まず `stop_flow` が一覧を使うかを決める：取り直し待ちでなければ捨てる。表示停止中なら捨てる（OV-R-2）。一覧を作った時刻（`now`）が `ResyncState` の `since`（最後に待ちに入った時刻）より前なら、前の待ちのときに頼んだ古い一覧なので捨てる。それ以外は使うと返し、`ResyncState` を `Synced` にする（取り直し待ちを終える）。使うときだけ `engine` が `key_flow`・`mouse_flow` を呼び、`key::resync(&PressedKeys)`・`mouse::resync(&PressedButtons)` で追跡を OS の状態に合わせる：追跡していて一覧にないものは離したとみなして項目を一覧の時刻で離し、一覧にあって追跡していないものは `SuppressedKeys`（ボタンは `Released` のまま）にする。表示中の項目は消さない |
| `InputLost` | `stop_flow` | 表示停止中は何もしない（追跡は表示停止に入ったときに空になり、解除のときに取り直す）。それ以外は `mouse::forget_click` でダブルクリックの 1 回目の記録を捨て（取りこぼしをまたいでまとめない。MOU-R-16）、`ResyncState` を `Awaiting { since: now }` にして `Effect::RequestPressedSnapshot` を返す（ADR-0006 の 5） |
| `Ui` | `control_flow`、`settings_flow` | `TogglePause` は `control_flow` が一時停止を切り替え、`SetPaused` は指定の状態にする（APP-R-5〜APP-R-7）。ほかは `settings_flow`：`OpenSettings` は `SettingsWindow::open` で、閉じていれば今の `EffectiveSettings` で `OpenSettings(Settings)`、開いていれば `FocusSettings` を返す（APP-R-4、APP-R-9）。`CloseSettings` は閉じて `CloseSettings` を返すだけ（捨てる値はない。APP-R-10、APR-INV-6）。`EditSettings` は開いているときだけ、値が `EffectiveSettings` と違えばそれを `EffectiveSettings` にして `Redraw` と `WriteSettings(serialize)` を返す（同じなら何も返さない。APR-R-19、APR-R-22）。どれも表示状態を変えない（APP-INV-7） |
| `SaveDone` | `settings_flow` | 失敗なら `Notify(Notice::SaveFailed)` を返す。`EffectiveSettings` は変えた値のまま（APR-R-20）。成功なら何も返さない |
| `System` | `mouse_flow` | `Engine` が持つ `DoubleClickSpec` を差し替え、次のクリックから `mouse::apply` に渡す（MOU-R-16）。R1 では `Engine` は `MonitorLayout` を持たない（配置は Shell が `system::snapshot` の値で `Frame::screen` を呼ぶ）。R2 の位置調整（`placement_from_drag`。APR-R-9〜APR-R-11）で `settings_flow` が持つようにする |
| `Tick` | `key_flow`（反復 3。続けて `engine` が表示列の `prune` を呼ぶ） | `key_flow::tick` が `key::settle_leftover` で時間の経った残ったキーの項目を足す（KEY-R-22）。消え終えた項目を表示列から除き、`Effect::Redraw` を返す（OV-R-3、KEY-R-17）。R2 でまとめの確定待ちを進める流れを足すときに、表示列の時間を進める処理も流れへ移す（14 節） |
| `Hotkey`（R3） | `privacy_flow` | `HiddenState::toggle_manual` で手動非表示を切り替える（PRV-R-1） |
| `HotkeyRegistered`（R3） | `privacy_flow` | 登録の結果でホットキーの登録状態（`HotkeyRegistration`）を更新する。起動時の失敗は `未登録` にして知らせ（PRV-R-26）、変更の失敗は今の登録を保つ（PRV-R-18, PRV-INV-9） |
| `Focus`（R3） | `privacy_flow` | `HiddenState::on_focus` で自動非表示を決め直す（PRV-R-7, PRV-R-12） |
| （どの Event の後でも） | `stop_flow` | 前回の `StopState`（`Engine` の状態として持つ）と今の `StopState`（`control::is_paused` と、R3 では `HiddenState::is_shown` から作る）を `shared::transition` で比べ、前回の値を今の値にする。`Enter` なら全機能の `stop`（`key`・`mouse`、R2 の `grouping::enter_stop`）と `DisplayList::clear` をこの 1 か所で呼び、`Effect::Redraw` を返す（OV-R-2）。`Leave` なら R2 の `grouping::leave_stop` を呼び、`ResyncState` を `Awaiting { since: now }`（取り直し待ち）にし、`Effect::RequestPressedSnapshot` を返す（OV-R-7、KEY-R-18、MOU-R-13、PRV-R-6） |

`engine` は、Event ごとの流れを呼んだ後に必ず `stop_flow` を呼ぶ。表示停止の規則は `stop_flow` だけが持ち、`engine` は呼ぶ順序だけを持つ（ARC-HC）。`Key` の `privacy_flow` と `Pressed` の `stop_flow` のように前段の流れが「捨てる／使う」を返すときは、`engine` はその値で次の流れを呼ぶかだけを決める。流れから流れは呼ばない（6 節）。F4 では、R1 の `Engine` は `MonitorLayout` を持たず、Shell が `system::snapshot` で読んだ値を `Frame::screen` に渡して `Screen::place` で配置する。

押下の取り直し待ち（`ResyncState`。`Engine` の状態として持ち、状態を変えるのは `stop_flow` だけ。待ちの間に押下と離しを捨てるのは `key_flow`・`mouse_flow` で、`ResyncState` を読むだけ。`Engine::new` も初期値と初期の `RequestPressedSnapshot` を `stop_flow` から得る）：
- 表示停止の解除（`Leave`）と起動（`Engine::new`）と取りこぼし（`InputLost`。表示停止中を除く）で `Awaiting { since: now }` になり、`since` 以降に作った一覧の `Event::Pressed` が届くと `Synced` に戻る。キューでその一覧より前にある入力は、解除の前や表示停止中、取りこぼしの間に押されたものかもしれないので、`key_flow`・`mouse_flow` が押下も離しも捨てる。これがないと、表示停止中ずっと押していたキーや、押下を取りこぼしたキーのオートリピートが新しい押下として表示される（OV-R-7・KEY-R-18・PRV-R-6 に反する）。
- 離しも捨ててよい理由：起動・解除で `Awaiting` になるのは、起動直後か、`Enter` で `key::stop`・`mouse::stop` が追跡を空にした後（KEY-INV-11）なので、待ちの間に届く離しはすべて押下を受け取っていないキー・ボタンのものである。KEY-R-18・MOU-R-13（MOU-INV-9）はその離しで何も表示せず状態も変えないことを求める。取りこぼしで `Awaiting` になったときは追跡中のキー・ボタンの離しも捨てるが、一覧が届くと `resync` が「追跡していて一覧にないもの」として離したとみなすので、項目は一覧の時刻で離される。
- 仕様書の型との対応：仕様書は `resync` を「起動時と表示停止の解除時に呼ぶ」とし、解除の直後の `SuppressedKeys` を `resync` の結果とする（KEY-INV-11）。構成では、その時点の OS の状態は一覧が届くまで分からないので、`Awaiting` の間を「すべてのキーとボタンが `SuppressedKeys`（ボタンは押下を受け取っていない `Released`）にある」状態として扱い、KEY-INV-6・MOU-INV-9 の扱い（状態を変えず何も表示しない）を当てる。一覧が届いたら `key::resync`・`mouse::resync` を呼び、それ以後は仕様書のとおり一覧で決まった `SuppressedKeys` で扱う。待ちの間に押して離したキー・ボタンは表示されない（OV-R-7 の側に倒す。待ちは入力スレッドの往復の間だけ）。
- 一覧が届かない場合：入力スレッドへの依頼が失敗したとき（ポストの失敗）と、一覧がキューのあふれで捨てられたときは、どちらもあふれと同じ「取りこぼした」を立てる。`event_loop` はキューを空にした後で `Event::InputLost` を渡し、`stop_flow` が待ちに入り直して頼み直す（ADR-0006 の 5）。`since` 以降に作った一覧ならどれでも待ちを終えるので、頼み直しの一覧で終わる。`since` との比較は `GetTickCount64` の分解能（10〜16 ms）の中では古い一覧を見分けられないが、それが起きるのは一覧を待つ間に表示停止に入って同じ刻みの中で解除したときだけである〔推論〕。入力スレッドが起動の後に止まった場合は、待ちが続いても、そもそも入力が届かないので表示は変わらない（その検出と知らせ方は ADR-0006 の未解決 4）。

### 5.3 jockey（Shell）の境界

関数の形だけを決める。中身の方式は各 ADR に従う。作ったモジュールは実装の形で書き、「（未）」はまだ作っていないもの（14 節）。

| モジュール | 公開するもの（関数の形） | 守るもの |
|---|---|---|
| `input` | `start(main_window: HWND, wake_message: u32) -> Result<InputGuard>`：入力スレッドを作り、Raw Input の受け取りを始める。積んだら `main_window` に `wake_message` をポストして起こす。失敗したら呼び出し側が APP-R-3 で知らせて終わる。`InputGuard::drain(&self) -> impl Iterator<Item = Queued { event, at }>`：起こし済みを下ろしてから、キューが空になるまで取り出す。`InputGuard::take_lost(&self) -> bool`：取りこぼしたかを読んで下ろす（キューを空にした後で呼び、立っていたら `Event::InputLost` を渡す）。`InputGuard::request_pressed_snapshot(&self)`：OS 上で押されているキー・ボタンの一覧を入力スレッドに作らせ、`Event::Pressed` として、作った時刻を `at` にして同じキューに積ませる（入力イベントとの順序を保つ）。頼めなければ取りこぼしを立てる。`InputGuard` を落とすと Raw Input の登録を外してスレッドを待つ（ADR-0006） | OS の通知を `KeyEvent`・`MouseInput` に変える（文字 `ch` の解決、左右の入れ替えを主・副に直す OV-R-12、F2 の `classify`）。入力を止めない・変えない（KEY-R-16, KEY-INV-12, MOU-INV-4）。ADR-0004、ADR-0006 |
| `overlay` | `create() -> Result<Overlay>`、`draw(&mut self, &Frame, &MonitorLayout) -> Result<()>`（中で `Frame::screen` の文字の大きさで各項目を測って切り上げ、`Screen::place` の位置に描く。項目がなければ隠す）、`hide(&mut self)` | クリックを通し、フォーカスを奪わない（APR-INV-8）。何もないときは描かない（APR-R-16）。ADR-0005 |
| `settings_file` | `read() -> Result<Option<Vec<u8>>>`（ファイルがなければ `Ok(None)`。何も書かない。あるのに読めなければ `Err` で、`event_loop` が `Warning::Broken` の `Loaded` にする〔APR-R-23〕）、`write(&str) -> Result<()>`（同じフォルダの `jockey.ini.tmp` に書いて `FlushFileBuffers` し、`MoveFileExW` で置き換える。失敗したら `jockey.ini.tmp` を消す）。パスは `GetModuleFileNameW` の exe のフォルダ | APR-R-20, APR-R-22, APR-INV-11。ADR-0008 |
| `instance` | `acquire() -> Result<Acquired>`（`First(InstanceGuard)` ｜ `AlreadyRunning`）、`notify_running()`、`listen(main: HWND) -> Result<()>`（管理者として動くときも 2 つ目の知らせを通す）。メインのウィンドウのクラス名 `MAIN_CLASS` と知らせのメッセージ `WM_APP_SECOND_INSTANCE` | APP-R-4, APP-R-17, APP-INV-1。ADR-0009 |
| `tray` | `create(main: HWND, message: u32) -> Result<Tray>`、`Tray::set_look(&mut self, Look)`（`Showing` ｜ `Paused`。メニューのチェックもこれに従う）。メニューで選ばれた操作と、トレイのウィンドウが受けたブロードキャストは `Notice`（`TogglePause` ｜ `OpenSettings` ｜ `Exit` ｜ `SettingChange` ｜ `EndSession`）にして、`main` へ `message`（`WPARAM` が `Notice`）で渡す。何をするかは `event_loop` が決める。メニューの項目は「一時停止」「設定」「終了」の順（app-control.md のルールの順）で、アイコンのダブルクリックは「設定」と同じ、右クリックでメニュー、左クリック 1 回は何もしない（APP-R-18、Q-APP-6 で決定。メニューでは「設定」を太字にする）。`WM_SETTINGCHANGE`・`WM_DISPLAYCHANGE`・`WM_DPICHANGED` はどれも `SettingChange` にする。トレイの再作成（`TaskbarCreated`）でアイコンを出し直す。`Tray` を落とすとアイコンを消す。アイコンは exe のリソース（表示中は ID 1、一時停止中は ID 2。一時停止中は図柄をグレースケールにして一時停止のマークを重ねたもの）を `LoadIconMetric` で DPI に合う小さいアイコンの大きさで読む | APP-R-1, APP-R-5, APP-R-8, APP-R-9, APP-R-11, APP-R-13, APP-INV-2 |
| `exit_confirm` | `ask() -> Answer`（`Exit` ｜ `Stay`）：所有者のないモーダルのタスクダイアログで「終了しますか？」と確かめ、答えを返す。すでに出ていれば新しく出さずに前面に出して `Stay`。呼ぶ側は `App`（`Engine` を含む）を借りていない所で呼ぶ。サインアウト・シャットダウンでは呼ばない（ADR-0010） | APP-R-11, APP-R-16, APP-INV-12〜APP-INV-14 |
| `settings_window` | `open(main, message, &Settings, &MonitorLayout, paused) -> Result<SettingsWindow>`（`Effect::OpenSettings` で作り、カーソルのあるモニタの中央に、その DPI の大きさで出して前面に出す）、`SettingsWindow::focus`（`FocusSettings`）、落とすと閉じる（`CloseSettings`）。`take_edit() -> Option<Settings>`（欄の値が最後に渡した値から変わっていれば返す → `UiCommand::EditSettings`）、`commit()`（文字サイズを確定する：欄を `TextSize::from_input` で読んで直す。欄からフォーカスが離れた・Enter・上下ボタン・閉じるとき。確定するまで `take_edit` は文字サイズの入力を返さない。APR-R-19）、`paused()`・`set_paused(bool)`（一時停止のチェック。`event_loop` が `Engine::is_paused` に合わせる）、`set_monitors(&MonitorLayout)`、`fit_dpi()`、`show_status(Notice)`（知らせの欄。値を変えると消す）。利用者の操作は `Notice`（`Edited` ｜ `Commit` ｜ `PauseChanged` ｜ `Close` ｜ `Exit` ｜ `DpiChanged`）にして `main` へ `message` でポストし（ウィンドウ手続きは `App` を借りない）、何をするかは `event_loop` が決める：表示先・隅の変更と文字サイズの確定は `EditSettings`、「閉じる」・Esc・閉じるボタンは確定してから `CloseSettings`、一時停止のチェックは `SetPaused`、「終了」は `exit_confirm::ask`。キーボードの操作はメッセージループが `dialog_message(&MSG)`（`IsDialogMessageW`）に先に通す。選んだモニタがないことは選択肢の文で示す（`MonitorLayout::target(..).substituted`。APR-R-6）。設定ウィンドウが閉じているときの知らせは `show_box(Notice)`（所有者のないメッセージボックス。同時に 1 つ） | APP-R-5, APP-R-9〜APP-R-11, APP-R-15, APP-R-17, APP-INV-4, APP-INV-5, APR-R-1, APR-R-2, APR-R-6, APR-R-19, APR-R-20 |
| `system` | `snapshot() -> Result<MonitorLayout>`：接続中のすべてのモニタ（`EnumDisplayMonitors`。識別子は `GetMonitorInfoW` のデバイス名 `\\.\DISPLAYn`、作業領域、`GetDpiForMonitor`。主モニタは `MONITORINFOF_PRIMARY`）。`event_loop` が起動時に読んで持ち、トレイの `SettingChange`（`WM_DISPLAYCHANGE`・`WM_SETTINGCHANGE`・`WM_DPICHANGED`）と設定ウィンドウの `DpiChanged` で読み直して、変わっていれば描き直す。`double_click() -> DoubleClickSpec`（起動時と `WM_SETTINGCHANGE` などで読み、`Event::System` で渡す） | APR-R-6〜APR-R-8, MOU-R-16。ADR-0007 |
| `clock` | `now() -> Millis`、`from_message_time(u32) -> Millis`（メッセージの 32 ビットの時刻を同じ 64 ビットの時計に載せる）。入力のイベント時刻と同じ時計を、巻き戻らない 64 ビットの ms にする | OV-R-5（2 つの時計を混ぜない）。ADR-0006 の 7・8 |
| `window`（共通の部品） | `create(class, procedure, ex_style, style, parent) -> Result<HWND>`（クラスを未登録なら登録して作る）、`default_procedure` | — （各モジュールが自分のウィンドウを作る手順を 1 か所にする） |
| `failure`（共通の部品） | `Failure`（どの手順で失敗したかと OS のエラー）、`at(step)`（`map_err(at("…"))` で手順の名前を付ける） | APP-R-3（何ができなかったかを知らせる） |

`tray` のウィンドウは、`TaskbarCreated` がブロードキャストで届くよう、表示しないトップレベルウィンドウにする（メッセージ専用ウィンドウはブロードキャストを受けない）。同じ理由で `WM_SETTINGCHANGE`・`WM_DISPLAYCHANGE`・`WM_ENDSESSION` もこのウィンドウで受け、`Notice` にしてメインのウィンドウへ渡す。

終了の確認をモーダルにした理由（ADR-0010）：当初はモードレスのウィンドウを `Engine` の `Effect` で開閉する案だったが、モーダルなループの中でもウィンドウ宛てのメッセージは配られる（ADR-0006 の 4）ので、所有者のないモーダルのタスクダイアログでも確認中に入力・表示・トレイの操作が続く。自前のウィンドウと、`Engine` の確認の状態と 4 つの `Effect` が要らなくなる。代わりに確認の状態（同時に 1 つ）は Shell が持ち、手で確かめる（E-MD-2）。確認やメッセージボックスの中から `event_loop` のウィンドウ手続きが呼び直されるので、`event_loop` は `App` を借りたままこれらを呼ばず、`App` を使っている最中に届いたメッセージは自分にポストし直して後で処理する。

## 6. 依存の向き

```
jockey（bin：Ui と Shell） ──→ jockey-app（Application） ──→ jockey-domain（Domain）
        └──→ windows（外部）
```

- クレートの向きは上の一方向だけ。逆向きと循環は Cargo が拒む。`jockey` は `jockey-domain` を依存に書かない。
- `jockey-domain` の中：各機能（`key`・`mouse`・`control`・`appearance`・`grouping`・`privacy`）が使ってよいのは `display` と `shared` だけ、`display` が使ってよいのは `shared` だけ。機能どうしは参照しない。いま実際に使うのは、`display`・`key`・`mouse` → `shared` で、`control`・`appearance` はどれも使わない（表示列の項目を ID でなく選ぶ関数で指すので、`mouse` は `display` を使わない）。
- `jockey-app` の中：`engine` → `flows`・`frame`（と `event`、`settings_doc` の `Loaded` の型、domain の `shared` の `Millis`）。流れ（`flows` の各モジュール）どうしは呼ばない。流れを呼ぶ順序と、前段の流れの結果で次を呼ぶかは `engine` が持つ（5.2 節）。`flows` → `item`・`settings_doc` と domain の各モジュール。`item` → domain の `key`・`mouse`・`grouping`（R2）・`shared`（中身の型と表記の関数）。`frame` → `item` と domain の `display`・`shared`・`appearance`。`settings_doc` → domain の `appearance`・`grouping`・`privacy`。
- `jockey` の中：`main` → `instance`・`event_loop`。`event_loop` → ほかのすべての Shell モジュールと `Engine`。Shell のモジュールどうしは、原則として互いを呼ばない（`event_loop` が束ねる）。例外は次の 2 つ：共通の部品（`window`・`failure`）はどのモジュールも使ってよい（状態を持たず、ほかの Shell のモジュールを呼ばない）。`input` → `clock`（入力の時刻を同じ時計に載せる。ADR-0006 の 8）。`tray` から `event_loop` への知らせは呼び出しではなく、メインのウィンドウへのポスト（`Notice`）で渡す。

## 7. 処理の流れ

```mermaid
sequenceDiagram
    participant OS as Windows
    participant IN as input（入力スレッド）
    participant Q as キュー
    participant LOOP as event_loop（メインスレッド）
    participant ENG as Engine（jockey-app）
    participant OV as overlay

    OS->>IN: WM_INPUT
    IN->>IN: マウスの移動だけなら捨てる。KeyEvent・MouseInput に変える
    IN->>Q: 積む
    IN-->>LOOP: 空から積んだときだけ起こす
    LOOP->>Q: 空になるまで取り出す
    loop イベントごと
        LOOP->>ENG: handle(event, at)。at はキューの 1 件の時刻
        ENG-->>LOOP: Effect の列
        LOOP->>LOOP: Effect を集める
    end
    opt 取りこぼしていた（take_lost）
        LOOP->>ENG: handle(InputLost, now)
        ENG-->>LOOP: RequestPressedSnapshot（入力スレッドへ一覧を頼む）
    end
    LOOP->>LOOP: Effect を実行（一覧の依頼・保存など）
    LOOP->>ENG: Redraw があれば frame(now)
    ENG-->>LOOP: Frame
    LOOP->>OV: draw(frame, monitors)：Frame::screen → 測る → Screen::place → 描く
    LOOP->>ENG: next_deadline(now)
    ENG-->>LOOP: Some(期限) なら SetTimer、None なら KillTimer
    Note over LOOP: 期限に WM_TIMER → handle(Tick, now) → 同じく描画とタイマーの更新
```

タイマーは次の期限があるときだけ動かす（NFR-2）。`Tick` 以外のイベントの後は今以前の期限が返ることがあるので、Shell は待ちを 1 ms 以上に丸める（すぐ `Tick` が来て追いつく）。`next_deadline` が返す期限：

| 期限 | 要件 |
|---|---|
| 長押しの秒数を出し始める時刻と、その後の 0.1 秒ごとの更新（押下中の項目があるときだけ。修飾キー単独の項目を含む） | OV-R-5, KEY-R-11 |
| 残ったキーの項目を足す時刻（残ったキーの待ちの起点 + しきい値。`key::leftover_deadline`） | KEY-R-22 |
| 表示時間の終わり（フェードの始まり） | OV-R-3, OV-R-4, APR-R-15 |
| フェード中の描画の間隔（フェード中の項目があるときだけ） | APR-R-15, APR-R-16 |
| まとめの確定待ちの終わり（R2） | GRP-R-3, GRP-R-8 |

ダブルクリックの 1 回目の記録（`PendingClick`）が古くなることは、次のクリックのときに時刻を比べて判定する。表示が変わらないので、そのためにタイマーで起きない。表示列が空で押下中のものもなければ `None` になり、メインスレッドは次の入力か操作まで眠る（APR-R-16）。

## 8. スレッドとキュー

詳細は ADR-0006。構成として守る約束：

- 入力スレッド：メッセージ専用ウィンドウで `WM_INPUT` を受け、マウスの移動だけのイベントは捨て、変換したイベント（文字 `ch` の解決を含む）をキューに積んでメインスレッドを起こす。メインスレッドから頼まれたら、OS 上の押下の一覧を作って `Event::Pressed` として同じキューに積む。ほかの処理（描画・`Engine`・ファイル）をしない。
- メインスレッド：メッセージループ、`Engine`、描画、トレイ、設定ウィンドウ、確認、設定ファイルの入出力。`Engine` と domain のすべての状態はメインスレッドだけが持つ。domain と app は `no_std` なのでロックを持たない（持てない）。
- メインスレッドは JocKey 固有のクラス名のメッセージ専用ウィンドウ（`event_loop` が作るメインのウィンドウ）を持ち、入力スレッドからの起床、タイマー、トレイからの知らせ（`Notice`）、二重起動の知らせ（ADR-0009）を受ける。どれもウィンドウ宛てなので、終了の確認などのモーダルなループの中でも配られる（ADR-0006 の 4、ADR-0010）。
- 時刻：キー・ボタンの時刻は OS のイベント時刻から作り、`Tick` の `now` も同じ時計（`clock`）から取る。
- キューは上限付きで、入力スレッドは待たない。あふれたらイベントを捨てて「取りこぼした」を立て、`event_loop` がキューを空にした後で `Event::InputLost` を `Engine` に渡す。`Engine` は取り直し待ちに入って押下の一覧を求める（ADR-0006 の 5）。押下の一覧の依頼に失敗したときと、一覧そのものがあふれで捨てられたときも同じ道で頼み直す。
- 表示停止の解除・起動・取りこぼしの後は、押下の一覧が届くまで `Engine` が取り直し待ちになり、キューで一覧より前にあるキー・ボタンの押下と離しを捨てる（OV-R-7、KEY-R-18、MOU-R-13、PRV-R-6。5.2 節）。

起動の順序（`main` → `event_loop`）：

実装では、4 の後に `system::snapshot()` の `MonitorLayout` を読んで `event_loop` が持ち（読めなければ APP-R-3 で知らせて終わる）、5 の前にメインのウィンドウ・`instance::listen`・`overlay::create()`・`tray::create` を用意する。

1. `instance::acquire`。2 つ目ならここで終わる（9 節）。
2. `settings_file::read` → `settings_doc::load`（9 節）。
3. `Engine::new(loaded, clock::now())` で `Engine` と初期の `Effect` の列を得る。`Engine` は取り直し待ちで始まり、初期の列には `RequestPressedSnapshot` がある（設定ファイルが壊れていれば `Notify(SettingsBroken)` も）。R3 では `RegisterHotkey(Hotkey)` もあり、その実行の結果が `Event::HotkeyRegistered` として戻る（失敗なら PRV-R-26）。
4. `system::double_click()` の `SystemInfo` を、最初のイベントとして `Engine::handle(Event::System(info), clock::now())` に渡し、返った `Effect` を初期の列に足す。`Engine::new` は `SystemInfo` を受け取らないので、`DoubleClickSpec` はこれで入る。キューの取り出しはまだ始めていないので、入力イベントはこれより後に処理される。`MonitorLayout` は `Engine` に渡さず、Shell が描くときに `overlay::draw` に渡す（5.2 節の `System`）。
5. `input::start` で入力スレッドを始める（失敗なら APP-R-3 で知らせて終わる）。
6. 初期の `Effect` の列を実行する。`RequestPressedSnapshot` は入力スレッドがないと頼めないので 5 の後に置く。一覧は 3 の時刻より後に作られるので、取り直し待ちを終える。
7. メッセージループに入る。

## 9. 設定ファイル・二重起動・痕跡

- 設定ファイル（ADR-0008）：起動時に `settings_file::read` → `settings_doc::load` → `Engine::new` → `Event::System`（順序の全体は 8 節）。ファイルがなくても作らない（APR-R-22）。壊れていたら `Effect::Notify(Notice::SettingsBroken)` で知らせる（APR-R-23。値の誤りは知らせない。APR-R-24）。保存は `Effect::WriteSettings` → `settings_file::write`（同じフォルダの `jockey.ini.tmp` から置き換え）→ `Event::SaveDone`。
- 二重起動（ADR-0009）：`main` の最初に `instance::acquire`。2 つ目なら `notify_running` で知らせて、終了の確認を出さずに終わる（APP-R-4, APP-R-16）。1 つ目は `event_loop` のメインのウィンドウで知らせを受け、`Event::Ui(UiCommand::OpenSettings)` として `Engine` に渡す。設定ウィンドウの開閉の状態は `Engine`（`control::SettingsWindow`）が持ち、開く（`Effect::OpenSettings`）か前面に出す（`Effect::FocusSettings`）かを決める（APP-R-4、APP-R-9。トレイの「設定」と同じ入口）。2 つ目は `AllowSetForegroundWindow` で前面に出る権利を渡すので、開いた（または既存の）設定ウィンドウが前面に出られる。
- 痕跡（NFR-4）：JocKey が書くのは exe のフォルダの `jockey.ini` と `jockey.ini.tmp` だけ。レジストリ・`%APPDATA%`・一時ファイルの置き場には書かない。レジストリの API（`Win32_System_Registry`）は `windows` の features に入れない（10 節）。Windows 自身が残す記録（トレイアイコンの表示の設定 `IconStreams`・`NotifyIconSettings`、実行の履歴など）は NFR-4 の対象外で、減らす工夫も消す手段も持たない（Q-APP-11 で決定）。トレイアイコンは `uID` で登録する（GUID は要らない）。
- 知らせ方（APP-R-17）：Windows に記録を残させるトースト通知とトレイのバルーン通知（`Shell_NotifyIconW` の `NIF_INFO`）は使わない。知らせは JocKey 自身のウィンドウで出す：起動できないとき（APP-R-3）はメッセージボックス、二重起動は設定ウィンドウそのもの（Q-APP-2）。`Effect::Notify`（設定ファイルの警告 APR-R-23、保存の失敗 APR-R-20、R3 のホットキーの登録の失敗 PRV-R-26）は、設定ウィンドウが開いていればその中の知らせの欄に、閉じていれば（閉じる操作で確定した値の保存に失敗したときも）所有者のないメッセージボックス（同時に 1 つ）で出す（`settings_window`。`Engine` は何を知らせるか〔`Notice`〕だけを決める）。メッセージボックスはモーダルなループに入るので、`event_loop` は自分にポストしてから `App` を借りていない所で出す。APR-R-23 の例の「トレイの通知」は APP-R-17 に反するので使わない（APP-R-17 を優先する）。

## 10. 境界を静的に守る方法

工程 3 で検査の入口（`cargo test-core` と検査のスクリプト）を用意し、ビルドのたびに回す。下の表の NFR-3／NFR-4 の行と「exe は 1 つ」の行の検査のスクリプトは `tools/check-nfr.sh`（品質のシナリオは [docs/quality.md](../quality.md)）。

| 確認項目 | 仕組み | いつ |
|---|---|---|
| ARC-MM：exe は 1 つ | `cargo metadata` で bin ターゲットが `jockey` の 1 つだけであることを確かめる | 検査のスクリプト |
| ARC-MM：公開範囲の外からモジュールの内部を参照しない | 機能のモジュールの中のファイルは非公開の `mod` にし、`mod.rs` の `pub use` だけを窓口にする（コンパイラが守る）。`[workspace.lints]` で `unreachable_pub = "deny"` | ビルド |
| ARC-MM／ARC-VS：Shell は app の窓口だけを使う | `crates/jockey/Cargo.toml` に `jockey-domain` を書かない（書かなければ名前を参照できない）。`cargo tree -p jockey --depth 1` が `jockey-app` と `windows` だけであることを確かめる | ビルド／検査のスクリプト |
| ARC-VS：循環がなく、Ui → App → Domain の一方向 | クレート間の循環は Cargo が拒む。向きは各 `Cargo.toml` の依存だけで決まる | ビルド |
| ARC-VS：Domain が Win32・外部・UI に依存しない | `jockey-domain` は依存なし、`jockey-app` は domain だけ。両方 `#![no_std]` と `#![forbid(unsafe_code)]`。`std::fs`・`std::net`・`std::thread`・`Instant::now` を書けないので、ファイル・ネットワーク・時計に触れない（NFR-3 と「時刻は引数」も構造で守る） | ビルド |
| ARC-VS：domain の中の機能どうしが独立 | `jockey-domain/tests/architecture.rs` が `src/<module>/**/*.rs` の `use crate::…` を読み、6 節で許した依存以外があれば失敗する | `cargo test-core` |
| ARC-HC：上位は流れだけ | `jockey-app/tests/architecture.rs` が、`engine.rs` は `flows`・`frame`・`event` と domain の `shared` だけを使い domain の機能を直接使わないこと、流れどうしが呼び合わないことを確かめる（表示停止に入る・抜けるときの処理も `flows::stop_flow` に置く）。`event_loop.rs` と `engine.rs` に状態の規則を書かないことはレビューで見る（関数の長さは `clippy::too_many_lines` で目安を出す） | `cargo test-core`／レビュー |
| ARC-SOLID：実装が 1 つの抽象がない | `rg -n '^\s*(pub(\(.*\))?\s+)?trait\s' crates/` の結果を、ADR に書いた trait の一覧と突き合わせる。いまは 0 個 | 検査のスクリプト |
| ARC-C4：図が構成と一致する | 図のノード名をクレート名・モジュール名と同じにする。`cargo tree` と `crates/*/src` のモジュールの一覧を図と照らす | レビュー |
| NFR-3／NFR-4：外に書かない・送らない | `windows` の features を使う API だけに絞る（`Win32_System_Registry`・`Win32_Networking_*` を入れない）。`clippy.toml` の `disallowed-methods`・`disallowed-types` で `std::fs`・`std::net`・`std::env::temp_dir` を禁じる（ファイルは `settings_file` が Win32 で扱う）。ファイルの API（`Win32::Storage::FileSystem`）を使うのが `settings_file.rs` だけであることを `rg` で確かめる。`clippy::print_stdout`・`print_stderr`・`dbg_macro` を deny にして、入力内容がログに出る道をふさぐ。Windows に記録を残させる通知を使わないこと（APP-R-17）は、`NIF_INFO`（トレイのバルーン）とトーストの API（`Windows.UI.Notifications`）が `crates/` に現れないことを `rg` で確かめる | ビルド（clippy）／検査のスクリプト |

いまの release の exe は `ws2_32.dll` を取り込まない（2026-12-26 に `objdump -p` で確認。`tools/check-nfr.sh` の QAS-3-1 がネットワークの関数を取り込まないことを確かめる）。ただし取り込む DLL はビルドの設定や std の作りで変わりうる（ADR-0002 の試作の exe は std の部品として取り込んでいた）ので、それだけには頼らず、上の禁止で守る。

## 11. 要件の未決が閉じる場所

未決の疑問の答えで変わるのは、下の場所だけになるようにした。

| 疑問 | 変わる場所 |
|---|---|
| Q-3（一時停止と非表示を同じ状態にするか） | `shared::StopState` の合成と、`control_flow`・`privacy_flow`。表示停止に入る・抜けるときの処理は `stop_flow` の 1 か所のまま |
| Q-6（秒数を出し始めるまでの時間と表記。1.0 秒・「1.2秒」に決定） | `item::HOLD_THRESHOLD`（R2 で `appearance` の `HoldThreshold` の既定値にする）と、`shared` の `HoldSeconds` の表記 |
| Q-APR-1（範囲と既定値） | `appearance` の値の型と `Default` |
| Q-APR-5（壊れた設定ファイルの扱い） | `settings_doc::load` の警告と、`settings_file`（退避するならフォルダの中に限る。APR-INV-11） |
| Q-APR-10（終了時の位置調整中の位置。Q-APR-6・Q-APP-4 は「変えたらすぐ保存」に決定） | `settings_flow` |
| Q-APR-9・Q-KEY-14（同時表示数と、横での上限） | `DisplayList` の上限（実行時の値）と、`Settings` の項目 |
| Q-APR-11（一時停止中のプレビュー） | `settings_flow` と `frame`（表示停止中の扱い） |
| Q-APR-14〜Q-APR-17（横の見せ方・向き・幅） | `appearance::arrange` と `overlay` の描き方 |
| Q-KEY-5・Q-KEY-6・Q-KEY-15〜Q-KEY-17・Q-KEY-20 | `key` の中 |
| Q-KEY-18（まとめる先）・Q-KEY-19（まとめと残ったキーのしきい値） | `key_flow` の `merge_target` と `item::HOLD_THRESHOLD`（F4 で設定値にする） |
| Q-KEY-7（日本語キーボードの表記） | `key::label` の表 |
| Q-KEY-8・Q-MOU-10（離す通知の取りこぼし） | `input`（OS の押下状態の読み取り）と、`Event::Pressed` を受ける `key_flow`・`mouse_flow` |
| Q-KEY-11（文字を決める配列） | `input` の文字の解決（`KeyEvent.ch`） |
| Q-MOU-2〜Q-MOU-5・Q-MOU-13 | `mouse` の中（Q-MOU-3・Q-MOU-4 を採るなら `overlay` と `Frame` に描くものが増える） |
| Q-MOU-11（JocKey 自身のウィンドウへのクリック） | `mouse_flow` か `input`（前面のウィンドウを見て捨てる） |
| Q-APP-6・Q-APP-8・Q-APP-10 | `tray` と `control` |
| Q-APP-9（設定ウィンドウが映ること） | `settings_window`・`exit_confirm` |
| Q-GRP-1〜Q-GRP-9・Q-GRP-12〜Q-GRP-17 | `grouping` の中と、`key_flow` の分岐 |
| Q-GRP-10（破棄するときにゼロで埋めるか） | 埋めるなら、domain の文字列を破棄時に埋める自前の型にする |
| Q-PRV-1〜Q-PRV-12 | `privacy`・`privacy_flow`・`hotkey`・`focus`（Q-PRV-7 は `settings_doc` も） |

## 12. 工程 3 で確かめる実験
実機の Windows 11（JIS 配列と Microsoft IME、US 配列）で、小さな使い捨ての exe か、反復ごとの JocKey で確かめる。合格の目安と落ちたときの対応は、各 ADR の表が正である。ここでは一覧と結果だけを持つ。「結果」の空欄は未実施。反復 1・2 の結果は、反復ごとに作った JocKey を開発者の実機（Windows 11、DPI 144）で動かし、PowerShell から送った入力（修飾キー単独と F24 だけ）とスクリーンショット・Get-Process で確かめたもの（2026-12-26）。

| ID | 確かめること | 正 | 結果 |
|---|---|---|---|
| E-IN-1 | メッセージ専用ウィンドウに `RIDEV_INPUTSINK` で登録して、他のアプリが前面のときに `WM_INPUT` が届くか | [ADR-0004](../adr/0004-input-raw-input.md) | 合格（反復 1。別のアプリが前面のときに、PowerShell から送ったキーが届いた。手で押したキーは利用者の操作で表示を確認） |
| E-IN-2 | `WM_INPUT` の `GetMessageTime` が押した時刻か（受け取る側が遅れても引きずられないか） | ADR-0004 | |
| E-IN-3 | 配列・Caps Lock・Shift ごとに `ToUnicodeEx`（状態を変えない指定）が正しい文字を返し、前面のアプリのデッドキーを壊さないか | ADR-0004 | |
| E-IN-4 | X1・X2・横ホイール、押した位置、左右の入れ替え、自前のダブルクリック判定が Windows と一致するか | ADR-0004 | |
| E-IN-5 | プログラムが送った入力とキー割り当てツールの入力が、割り当て後のキーとして届くか（OV-R-11） | ADR-0004 | 一部（反復 1。プログラムが送った入力（keybd_event）は表示される。キー割り当てツールの入力は未確認。残りを確かめるまで、ADR-0004 の切り替えの条件は判定しない） |
| E-IN-6 | 管理者として動くアプリが前面のときに届くか、そこで離したキーを取り直せるか（OV-R-10、Q-KEY-8）。予備の案の低レベルフック | ADR-0004 | |
| E-IN-7 | マウスを速く動かし続けたときの CPU と、他のアプリのカーソルの遅れ | ADR-0004 | |
| E-IN-8 | Windows が先に取るキー（Alt・Win を押したままの `Tab`）の押す・離すが、Raw Input と低レベルフックのそれぞれに届くか | ADR-0004 | 記録済み（2026-12-26、利用者の実機で Raw Input と低レベルフックを同時に記録）。`Tab` の押すは Raw Input に 1 回も届かず離すだけが届き、フックには両方が届いた。2 回目以降の `Tab` も同じ。Alt・Win 自体の押す・離すは届いた。Raw Input のまま、離すで補う（ADR-0004 の 2026-12-26 の改訂、KEY-R-23） |
| E-RD-1 | `d2d1.dll`・`dwrite.dll` を gnu ターゲットでリンクして起動できるか、exe の増分 | [ADR-0005](../adr/0005-overlay-rendering.md) | 合格（反復 1。release の exe は 535,167 バイト（反復 2 で 588,458 バイト）、依存 DLL は OS 標準のものだけ） |
| E-RD-2 | 角丸の背景・日本語・カラー絵文字が縁のにじみなく描けるか | ADR-0005 | |
| E-RD-3 | クリックの透過、フォーカスを奪わないこと、タスクバー・Alt+Tab に出ないこと、位置調整モードのドラッグ | ADR-0005 | |
| E-RD-4 | フェード中・長押し中の CPU と、何もないときに起きないこと | ADR-0005 | 合格（反復 1・2。何もしないとき 10 秒間・5 秒間×8 回の CPU 時間の差分が 0、フェードして消えるまでの 3 秒間も 0。release の作業セットは約 23 MB。長押し中の CPU は 2026-12-26 に利用者が実機で確かめ、問題なし〔品質の手順 M-3。数値の記録なし〕） |
| E-RD-5 | OBS のキャプチャに映るか、全画面のアプリの上に出るか | ADR-0005 | |
| E-RD-6（任意） | DirectComposition でクリックの透過と表示が両立するか | ADR-0005 | |
| E-TH-1 | メインスレッドがメニュー・モーダルなループの中でも、入力スレッドからの起床が配られ表示が続くか | [ADR-0006](../adr/0006-threads-and-event-queue.md) | |
| E-TH-2 | キューのあふれ方と、取り直しの後に押下が残らないこと | ADR-0006 | |
| E-TH-3 | `GetMessageTime` と `GetTickCount64` から作った時刻が一致するか | ADR-0006 | |
| E-TH-4 | 何もないときに両スレッドが起きないか | ADR-0006 | 合格（反復 1・2 で何もしないときの CPU 時間の差分が 0。2026-12-26 に何もしない 60 秒間のコンテキストスイッチが 0（[quality.md](../quality.md) の QAS-2-1）） |
| E-DPI-1 | devShell の `windres` で埋め込んだマニフェストで PerMonitorV2 が効くか | [ADR-0007](../adr/0007-dpi-awareness.md) | 合格（反復 1。windres で埋め込み、ウィンドウが PerMonitorV2 と判定され DPI 144 で描かれた） |
| E-DPI-2 | DPI の混在するモニタの間で表示先を変えて、ぼやけず同じ大きさに見えるか | ADR-0007 | |
| E-DPI-3（欠番） | NFR-5 の下限を 1703 に上げ、確かめる対象（1607 での PerMonitor v1 への切り替え）がなくなったので取り下げた | ADR-0007 | |

構成・設定ファイル・二重起動・終了の確認の実験（この文書と ADR-0003・ADR-0008・ADR-0009・ADR-0010 の分）。結果はまだない：

| ID | 確かめること | 合格の目安 | 落ちたら |
|---|---|---|---|
| E-MD-1 | devShell で `cargo test-core`（`--target x86_64-unknown-linux-gnu`）が通るか（ホスト向けの std とリンカがあるか） | 通る | flake の devShell にホスト向けの target とリンカを足す（ADR-0002） |
| E-MD-2 | 終了の確認（所有者のないモーダルのタスクダイアログ。ADR-0010）を出している間も、表示が続き、トレイメニューからの一時停止・再開ができ、もう一度「終了」を選ぶと前面に出るか（反復 4 では設定ウィンドウの開閉も）。確認中のサインアウト・シャットダウンで確認が残らずに終わるか | APP-R-16 のとおりに動く | ADR-0010 の表に従う |
| E-MD-3（欠番） | 取り下げた。トレイアイコンを `uID` と GUID で登録したときに Windows が残す記録の違いを調べる実験だったが、Windows 自身が残す記録は NFR-4 の対象外と決めた（Q-APP-11）ので、確かめる理由がない。ID は再利用しない | — | — |
| E-ST-1 | 書き込みできないフォルダで保存すると失敗が返り、`jockey.ini.tmp` も残らず、フォルダの外に何も書かれないか。保存中に強制終了しても `jockey.ini` が前か後の内容のどちらかであるか | すべて満たす | `settings_file::write` の手順を見直す（ADR-0008） |
| E-SI-1 | 2 つを同時に起動すると 1 つだけが常駐するか。強制終了の後にすぐ起動して、二重起動と誤らないか。2 つ目の起動で、常駐中の JocKey の設定ウィンドウが前面に出るか。ユーザーの簡易切り替えで別の利用者が起動した JocKey と互いに干渉しないか（`Local\` のミューテックスと `FindWindowExW(HWND_MESSAGE, …)` の探す範囲） | すべて満たす | 探し直しの時間や前面に出す手順を見直す（ADR-0009） |
| E-SI-2 | 管理者として動く 1 つ目に、普通の権限の 2 つ目が二重起動と判定でき、知らせが届くか（ミューテックスの権限と UIPI）。開けないときに `CreateMutexW` が返すエラーの値を記録する | 判定でき、届く | 知らせ方を見直し、ADR-0009 を更新する |

## 13. ADR の一覧

| ADR | 題名 | Status |
|---|---|---|
| [ADR-0001](../adr/0001-language-rust.md) | 言語に Rust を使う | Accepted |
| [ADR-0002](../adr/0002-nix-mingw-cross-build.md) | Nix flake で WSL から Windows 向けにクロスビルドする | Accepted |
| [ADR-0003](../adr/0003-workspace-three-crates.md) | Cargo workspace を層ごとの 3 クレートに分ける | Accepted |
| [ADR-0004](../adr/0004-input-raw-input.md) | キーボード・マウス入力の受け取り方：Raw Input（RIDEV_INPUTSINK） | Accepted |
| [ADR-0005](../adr/0005-overlay-rendering.md) | オーバーレイの描画方式：レイヤードウィンドウ 1 枚 + Direct2D / DirectWrite + UpdateLayeredWindow | Accepted |
| [ADR-0006](../adr/0006-threads-and-event-queue.md) | スレッドとイベントの受け渡し：入力スレッドとメインスレッドの 2 本 | Accepted |
| [ADR-0007](../adr/0007-dpi-awareness.md) | DPI への対応：アプリのマニフェストで PerMonitorV2 を宣言し exe に埋め込む | Accepted |
| [ADR-0008](../adr/0008-settings-file-ini.md) | 設定ファイルは exe と同じフォルダの jockey.ini（自前の INI 風）にする | Accepted |
| [ADR-0009](../adr/0009-single-instance.md) | 二重起動を名前付きミューテックスで判定し、メッセージ専用ウィンドウへ知らせる | Accepted |
| [ADR-0010](../adr/0010-exit-confirm-task-dialog.md) | 終了の確認を、所有者のないモーダルのタスクダイアログで出す | Accepted |
| [ADR-0011](../adr/0011-release-on-tag.md) | タグの push で GitHub Actions がリリースを作る | Accepted |


## 14. 反復ごとの実装の状況と暫定

工程 3 は WF-PROTO で進める。本文は R1 の目標の構成を書き、ここには反復ごとに作ったもの、まだ作っていないもの、目標と違う暫定・簡略化（理由と、目標の形にする時期）を書く。暫定を目標の形にしたら、その行を消す。

### 14.1 作ったもの

| 反復 | 作ったもの |
|---|---|
| 1 | 3 クレートの骨組みと検査（10 節）。F1 のキーの表示と F2 のクリックの表示の中心。入力スレッド（ADR-0004、ADR-0006）、オーバーレイ（ADR-0005）、トレイのアイコンとメニュー、マニフェストの埋め込み（ADR-0007） |
| 2 | 長押しの秒数（OV-R-5）、ダブルクリック（MOU-R-16）、トレイからの一時停止・再開（APP-R-5〜APP-R-8）、取りこぼしの取り直し（`Event::InputLost`。ADR-0006 の 5）、二重起動の判定と知らせ（ADR-0009）、終了の確認（ADR-0010）、サインアウト・シャットダウンでの片付け（APP-R-16） |
| 3 | F1 の長押しと同時押しのルール（反復 2 の後の決定）：修飾キー単独の長押しの秒数（Q-KEY-13）、長押し中の項目への同時押しのまとめ（KEY-R-21）、組み合わせの一部を離したときの残ったキーの項目（KEY-R-22。`LeftoverWait` と、その期限による `Tick`） |
| 4（前半） | F4 の中心（R1）：domain の `appearance`（表示先のモニタ・隅・文字サイズの型、`MonitorLayout::target`、整数の `arrange`・`resolve_placement`）と `control::SettingsWindow`、app の `settings_doc`（`jockey.ini` の文書の読み書き）・`flows::settings_flow`（設定ウィンドウの開閉、`Draft` の編集・保存、保存の失敗と壊れたファイルの知らせ）・`Frame::screen`／`Screen::place`、`Engine::new(Loaded, now)`。Shell の配置を `Screen::place` に替え（`overlay::layout` を消した）、`system::snapshot` を `MonitorLayout` にした |
| 4（後半） | Shell の F3・F4 の残り：`settings_file`（`jockey.ini` の読み書き。ADR-0008）、`settings_window`（表示先のモニタ・隅・文字サイズ・一時停止・終了・保存・取り消しと知らせの欄。キーボードだけで操作でき、DPI に合わせる）、`Effect` の実行と `Event::SaveDone` の送り返し、閉じているときの知らせのメッセージボックス、トレイの「設定」とダブルクリック、二重起動の知らせを `UiCommand::OpenSettings` にした（`already_running` を消した）、`system::snapshot` を全モニタにして変化の知らせで読み直す。app に `UiCommand::SetPaused` を足した |
| 4 の後 | Windows が押すを先に取るキー（E-IN-8）の補い：押すのない通常キーの離すを、修飾キーが押されていれば押して離した組み合わせにする（KEY-R-23。`KeyAction::Tap`） |
| 4 の後（R1 の仮の案の決定。2026-12-26） | 長押しのしきい値を 1.0 秒に（Q-6）。設定ウィンドウを「変えたらすぐ保存」に（Q-APR-6：保存・取り消しのボタンと `UiCommand::SaveSettings`・編集中の値〔`SettingsWindow<D>` の `D`、`State::saving`〕を消し、`EditSettings` で効かせて `WriteSettings` を返す。文字サイズは確定したときだけ渡す）。背景の不透明度を要件の既定値 70% に、文字のフォント Yu Gothic UI を要件の既定値にした。縦で高さに収まらないときの扱いを APR-R-35 として決定し、幅に収まらない項目も高さと同じ扱いにした（`arrange` に作業領域の大きさ `bound` を渡す）。`MonitorId::new` が「primary」を拒む（設定ファイルで主モニタの指定に化けないように。`PRIMARY_VALUE`） |

### 14.2 まだ作っていないもの（R1）

なし（R1 の範囲の機能は反復 4 の後半でそろった。実機での確認は 12 節の実験）。

### 14.3 暫定・簡略化

| 項目 | 目標（本文） | いまの実装 | 理由 | 目標の形にする時期 |
|---|---|---|---|---|
| `Tick` の処理 | 各流れが時間を進める | `key_flow::tick` が残ったキーの待ちを進め（反復 3）、表示列の `prune` は `engine` が直接呼ぶ | 表示列の時間を進める流れを作る理由がまだない | R2（まとめの確定待ちを進める流れを足すとき） |

### 14.4 実装に合わせて本文を直したもの（暫定ではない）

反復 1〜4 の実装で分かったことで、目標の構成そのものを改めたもの。

| 変更 | 理由 | 直した所 |
|---|---|---|
| `KeyEvent` と押下の一覧から時刻をなくし、時刻はキューの 1 件（`Queued { event, at }`）と `Engine::handle` の `now` だけで渡す。押下の一覧は `Event::Pressed { keys, buttons }` | 同じ時刻を値と引数の 2 か所に持たない。domain の関数は時刻を引数で受け取る | 5.1・5.2・7 節、ADR-0004・ADR-0006 |
| 取りこぼしは `Event::InputLost` で `Engine` に渡し、`Engine` が取り直し待ちに入って一覧を求める | 取りこぼしから一覧が届くまでの間のオートリピートを捨てるため（ADR-0006 の改訂） | 5.2・7・8 節、ADR-0006 |
| `input::start(main_window, wake_message)`、`InputGuard::drain`・`take_lost` | 起こす相手とメッセージを `event_loop` が決め、取り出しと取りこぼしの読み取りを分ける | 5.3 節 |
| 共通の部品 `window`・`failure` を置く | ウィンドウを作る手順と、起動の失敗の知らせ方を 1 か所にする | 3・4・5.3・6 節 |
| `tray::create(main, message)`・`set_look`、トレイのウィンドウが受けた操作とブロードキャストを `Notice` にしてメインのウィンドウへポストする | `tray` が `event_loop` を呼ばずに済み（6 節）、何をするかは `event_loop` が決める | 5.3・6 節 |
| 終了の確認は `exit_confirm::ask()`（所有者のないモーダルのタスクダイアログ） | ADR-0010 | 4・5.2・5.3 節 |
| 表示列の項目を ID ではなく選ぶ関数で指し、ダブルクリックの置き換えは `rehold_newest` で行う。`mouse` は `display` に依存しない | ID を配って覚えておく状態が要らない | 5.1・5.2・6 節 |
| `KeyEvent::down` は Shift なし・ありの両方の文字を持ち、どちらを使うかは `key` が項目の修飾キーで選ぶ。入力スレッドは自分で Shift の押下を追わない（ADR-0004 の 8 の「入力スレッドが受けた左右 Shift」は使わなくなった） | 同時押しのまとめ（「a」に Shift を足して「A」）と残ったキーの項目（Shift を離して「a」）で、押した後に Shift の有無が変わる（KEY-R-21, KEY-R-22） | 5.1 節。ADR-0004 の 8 の記述は未修正 |
| ダブルクリックにまとめるボタンは左・右・中だけ（内部の `DoubleButton`。X1・X2 はまとめない） | X1・X2 のダブルクリックの表記が決まっていない（Q-MOU-13 の暫定） | 5.1 節 |
| `Engine::new(Loaded, now)`（`Settings` ではなく読み込みの結果を受け取る） | 設定ファイルが壊れていたことの知らせ（APR-R-23）を、ほかの知らせと同じく `Effect::Notify` で出すため | 5.2・8・9 節 |
| 配置は `Frame::screen(&MonitorLayout) -> Screen` と `Screen::place(&[Size]) -> Placed`（`frame::place(&Frame, &[Size], &MonitorLayout)` の案を 2 段にした）。`overlay` は `draw(&Frame, &MonitorLayout)` の中で測って `place` を呼ぶ（`measure` を公開しない） | 測るには表示先のモニタの DPI と文字の大きさが先に要るので、表示先を決める段と位置を決める段を分けた。配置の計算は `jockey-app` にあり、`overlay` は測って描くだけ（ADR-0005 の 4 の目的は保つ） | 3・5.2・5.3・7 節 |
| R1 では `Engine` は `MonitorLayout` を持たず、`Event::System` にも足さない | R1 で `Engine` がモニタを使う処理がない（配置は Shell が `Frame::screen` に渡す）。位置調整（R2）で要る | 5.2・8 節 |
| 設定ウィンドウの開閉の状態は domain の `control::SettingsWindow`（開いているかだけ）で、`settings_flow` が持つ。二重起動とトレイの「設定」・ダブルクリックは同じ `UiCommand::OpenSettings` | F3 の「同時に 1 つ・開いていれば前面に出す」（APP-R-9）を守る。値は変えた時点で `EffectiveSettings` にして保存する（Q-APR-6）ので、F4 の編集中の値を持つ型は要らない。入口で振る舞いが変わらない | 5.1・5.2・9 節 |
| `Effect::SetTray` は作らない。`event_loop` が `Event::Ui` を渡すたびに `Engine::is_paused` を読み、トレイの見た目・メニューのチェックと設定ウィンドウの一時停止のチェックを合わせる | 一時停止の状態は `Engine` の 1 か所にあり、変わるのは `Event::Ui` のときだけなので、`Effect` を足さなくても見た目は常に状態と一致する（APP-INV-4） | 5.2 節 |
| `UiCommand::SetPaused(bool)`（設定ウィンドウの一時停止のオン・オフ）を `TogglePause` と分けて足し、domain に `AppState::set_paused` を足した | 設定ウィンドウでは「指定した状態がすでに今の状態なら何も変わらない」（APP-R-5）。この規則を Shell に置かないため | 5.1・5.2 節 |
| `settings_file::read` は `Result<Option<Vec<u8>>>`。あるのに読めないときは `event_loop` が `Warning::Broken` の `Loaded` にする | 読めないファイルを「ない」と扱うと、壊れていることを知らせずに既定値で動く（APR-R-23） | 5.3 節 |
| 設定ウィンドウの操作は `settings_window::Notice` にしてメインのウィンドウへポストし、`event_loop` が `Event::Ui` にする（トレイと同じ形）。トレイの `WM_DISPLAYCHANGE`・`WM_DPICHANGED` は `SettingChange` にまとめる | ウィンドウ手続きは `App` を使っている最中（欄の書き換えの通知など）にも呼ばれるので、`App` を借りずに済むようにする。読み直す値（ダブルクリック・モニタ）はどれも安いので分けない | 5.3 節 |

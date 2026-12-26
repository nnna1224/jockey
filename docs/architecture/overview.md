# JocKey の構成

JocKey（押したキーとマウス操作を画面に重ねて表示する Windows 向けツール）の構成を決める。要件は [docs/requirements/](../requirements/overview.md) が正で、ここでは要件をどの単位に置き、どう流すかだけを書く。決定の理由と代わりの案は [ADR](#13-adr-の一覧) に書く。

採用した原則（[AGENTS.md](../../AGENTS.md)）：ARC-MM、ARC-HC、ARC-VS、ARC-SOLID、ARC-C4、ARC-ADR。

いまのコードは 1 クレートの試作（`src/main.rs`）である。ここに書く構成へは工程 3 で移す。型名・関数名は仕様書の「型・関数」に合わせた案で、工程 3 で細部が変わってよい。

## 1. 品質の要求と構成での扱い

| 要求 | 構成での扱い |
|---|---|
| NFR-1 速度 | 入力は Raw Input で受け、システムの入力を同期で待たせない（ADR-0004）。受け取りは専用の入力スレッドで行い、メインスレッドが描画中やメニューの中でも受け取りが止まらない（ADR-0006）。`Engine` は I/O を持たない純粋な処理で、1 イベントの処理は短い |
| NFR-2 軽量 | 何も動いていないときはタイマーを止め、メインスレッドは眠る（`Engine::next_deadline` が `None`。7 節）。マウスの移動だけのイベントは入力スレッドで捨てる（MOU-INV-7）。依存 DLL は Windows 標準だけで、exe は 1 つ（ADR-0002、ADR-0005） |
| NFR-3 安全 | 入力内容を処理して状態に持つのは domain と app だけで、両クレートは `no_std` で、domain は依存なし、app の依存は domain だけなので、ファイルにもネットワークにも触れられない（ADR-0003）。Shell の `input` とキューは入力をメモリ上で渡すだけ。Shell でファイルに触れるのは `settings_file` だけで、書くのは `Settings` だけ（ADR-0008、APR-INV-7。10 節の検査） |
| NFR-4 痕跡を残さない | JocKey が書くのは exe のフォルダの `jockey.ini` と保存中の `jockey.ini.tmp` だけ（ADR-0008）。二重起動の判定は実行中だけのミューテックスとウィンドウで行う（ADR-0009、APP-R-17）。Windows 自身が記録するもの（Q-APP-11）は 9 節 |
| NFR-5 対応する OS | Windows 10 1703 以降と Windows 11 の x64。この下限は PerMonitorV2（1703 から。ADR-0007）から来る。キーの文字を求める `ToUnicodeEx` の「キーボードの状態を変えない」指定（1607 から。ADR-0004）は、この範囲のすべての OS で使える |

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
        os["Windows<br/>Raw Input・Direct2D/DirectWrite・UpdateLayeredWindow・<br/>Shell_NotifyIcon・名前付きミューテックス"]
    end
    operator --> os
    os -- "WM_INPUT（RIDEV_INPUTSINK）" --> inputth
    inputth -- "キューに積む＋メインを起こす" --> mainth
    mainth -- "描画・トレイ・ウィンドウ" --> os
    mainth -- "読み込み（起動時）／保存（保存を押したとき）" --> file
```

### Component

ノード名はクレート名・モジュール名と同じにする。矢印は「呼ぶ・使う」。Shell のモジュールは `jockey-app` が出す型（`Event`・`Frame` など）も使うが、図には呼び出しだけを描く。domain の機能どうしに矢印はない（10 節の検査で守る）。R2・R3 のモジュールは名前に添えて示す。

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
    end
    subgraph app["jockey-app（no_std・純粋）"]
        engine["engine<br/>Engine（流れだけ）"]
        flows["flows<br/>key / mouse / control / settings / stop / privacy（R3）"]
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
    event_loop --> input & overlay & tray & settings_window & exit_confirm & settings_file & system & clock & hotkey & focus
    event_loop --> engine
    engine --> flows & item & frame
    flows --> item & frame & settings_doc
    flows --> key & mouse & control & appearance & grouping & privacy & display & shared
    item --> key & mouse & grouping & shared
    frame --> item & appearance & display & shared
    settings_doc --> appearance & grouping & privacy
    key & mouse & appearance & grouping & privacy --> shared
    mouse --> display
    display --> shared
```

## 4. ディレクトリとクレート・モジュール

```
jockey/
├─ Cargo.toml                 # [workspace]。default-members = ["crates/jockey"]、[workspace.lints]、
│                             # [profile.release] lto = true, codegen-units = 1
├─ clippy.toml                # disallowed-methods / disallowed-types（10 節）
├─ .cargo/config.toml         # alias test-core（domain と app を Linux 向けにテスト）
├─ flake.nix                  # ADR-0002
├─ docs/requirements/  docs/architecture/  docs/adr/
└─ crates/
   ├─ jockey-domain/          # lib。#![no_std] + alloc、#![forbid(unsafe_code)]。依存なし
   │  ├─ src/lib.rs           # pub mod shared, display, key, mouse, control, appearance, grouping, privacy
   │  ├─ src/shared/          # 時刻、修飾キー、キー、長押しの秒数、表示停止の合成
   │  ├─ src/display/         # 表示列 DisplayList<T>
   │  ├─ src/key/             # F1
   │  ├─ src/mouse/           # F2
   │  ├─ src/control/         # F3
   │  ├─ src/appearance/      # F4
   │  ├─ src/grouping/        # F5（R2）
   │  ├─ src/privacy/         # F6（R3）
   │  └─ tests/architecture.rs   # 機能どうしの import の検査（10 節）
   ├─ jockey-app/             # lib。#![no_std] + alloc、#![forbid(unsafe_code)]。依存：jockey-domain
   │  ├─ src/lib.rs           # 公開の窓口（5.2 節）
   │  ├─ src/engine.rs        # 束ねる上位：Event を flows へ振り分け、Effect を集めるだけ
   │  ├─ src/flows/           # key_flow, mouse_flow, control_flow, settings_flow, stop_flow, privacy_flow（R3）
   │  ├─ src/item.rs          # 表示列の中身 enum Item
   │  ├─ src/frame.rs         # 描画モデル Frame と配置 place
   │  ├─ src/settings_doc.rs  # 設定ファイルの文書 ⇔ Settings（ADR-0008）
   │  └─ tests/               # architecture.rs（engine の import の検査）と、仕様書のシナリオのテスト
   └─ jockey/                 # bin（exe 1 つ）。依存：jockey-app、windows
      └─ src/
         ├─ main.rs           # #![windows_subsystem = "windows"]。instance と event_loop を呼ぶだけ
         ├─ event_loop.rs     # 束ねる上位：メッセージループ、キューの取り出し、Engine の呼び出し、Effect の実行、タイマー
         ├─ instance.rs       # 二重起動の判定と知らせ（ADR-0009）
         ├─ input/            # Raw Input の受け取りと変換、入力スレッド（ADR-0004、ADR-0006）
         ├─ overlay/          # レイヤードウィンドウと Direct2D/DirectWrite の描画（ADR-0005）
         ├─ tray.rs           # F3 のトレイアイコンとメニュー
         ├─ settings_window/  # F3 の枠と、appearance_section、grouping_section（R2）、privacy_section（R3）
         ├─ exit_confirm.rs   # F3 の終了の確認（モードレス。APP-R-16）
         ├─ settings_file.rs  # jockey.ini の読み書き（ADR-0008）
         ├─ hotkey.rs         # F6 のホットキー（R3）
         ├─ focus.rs          # F6 のパスワード欄・前面アプリの検出（R3）
         ├─ system.rs         # モニタの配置と DPI（ADR-0007）、ダブルクリックの判定値
         └─ clock.rs          # 今の時刻 Millis（入力のイベント時刻と同じ時計）
```

- 機能のモジュール（`key` など）の中のファイルは非公開にし、`mod.rs` の `pub use` だけを窓口にする（ARC-MM、ARC-VS の「公開 API 1 つ」）。
- R2・R3 のモジュール（`grouping`・`privacy`・`hotkey`・`focus` と設定ウィンドウの節）は、そのリリースで作る。R1 では置かない。

各モジュールが持つ要件：

| 機能 | domain | app | Shell |
|---|---|---|---|
| 共有 | `shared`、`display` | `engine`、`item`、`frame`、`flows::stop_flow`（表示停止に入る・抜ける） | `event_loop`、`clock`、`system` |
| F1 キー表示 | `key` | `flows::key_flow` | `input`、`overlay` |
| F2 マウス表示 | `mouse` | `flows::mouse_flow` | `input`、`overlay` |
| F3 アプリ操作 | `control` | `flows::control_flow` | `tray`、`settings_window`、`exit_confirm`、`instance` |
| F4 見た目と位置 | `appearance` | `settings_doc`、`flows::settings_flow`、`frame` | `settings_window::appearance_section`、`settings_file`、`overlay` |
| F5 まとめ（R2） | `grouping` | `flows::key_flow` の中で F1 の結果を受ける | `settings_window::grouping_section` |
| F6 非表示（R3） | `privacy` | `flows::privacy_flow` | `hotkey`、`focus`、`settings_window::privacy_section` |

## 5. 公開 API

### 5.1 jockey-domain

各機能は `mod.rs` の `pub use` で出すものだけを公開する。「要件」の列は仕様書の型・関数と、守るルール・不変条件の ID。

| モジュール | 公開するもの（関数の形） | 要件 |
|---|---|---|
| `shared` | `Millis`（単調に増える ms。Shell が OS の時刻から作る）、`Span` | OV-R-3, OV-R-5 |
| | `Modifier`、`ModifierSet`、`Key`、`MainKey` | F1 の `Key`・`Modifier`・`ModifierSet`。KEY-INV-2、KEY-R-19 |
| | `KeyEvent { key, down, ch: Option<char>, at: Millis }`。`ch` は押した瞬間の配列・Shift・Caps Lock で入力される文字で、Shell の `input` が求める | F1 の `KeyEvent`・`KeyboardLayout`・`CapsLock`。KEY-R-2, KEY-R-4, KEY-INV-16 |
| | `HoldSeconds`、`hold_seconds(pressed_at, released_at: Option<Millis>, now, threshold: Span) -> Option<HoldSeconds>`、`HoldSeconds` の表記（「1.2秒」） | F1 の `hold_seconds`、F5 の `hold_seconds`。OV-R-5, KEY-R-11, KEY-INV-15, GRP-R-10, GRP-INV-10, Q-6 |
| | `StopState { paused, hidden }`、`is_stopped(&self) -> bool`、`transition(old, new) -> StopTransition`（`Enter` ｜ `Leave` ｜ `Unchanged`） | OV-R-1, OV-R-2, OV-R-7, APP-INV-3, PRV-INV-4, PRV-INV-6, Q-3 |
| `display` | `DisplayList<T>`：`new(cap)`、`push(&mut self, T, at) -> (ItemId, Option<T>)`（押し出した項目を返す）、`replace(id, T, at)`、`release(id, at)`、`remove(id)`、`tick(now, display: Span, fade: Span)`、`clear()`、`iter()`、`next_deadline(now, display, fade) -> Option<Millis>`。`Phase`（`Held` ｜ `Shown(since)` ｜ `Fading(since)`）。上限 N は実行時の値 | F1 の `DisplayList`・`push`・`apply`・`tick`、F2 の `LabelPhase`。OV-R-3, KEY-R-3, KEY-R-12, KEY-R-13, KEY-R-20, KEY-INV-1, KEY-INV-10, KEY-INV-17, MOU-R-4, MOU-R-14, MOU-R-15, MOU-INV-8, MOU-INV-10, Q-APR-9 |
| `key`（F1） | `KeyState`（`ModifierTracker`・`HeldKeys`・`SuppressedKeys` を持つ）：`recognize(&mut self, KeyEvent) -> Option<KeyAction>`、`on_mouse(&mut self) -> Option<KeyAction>`、`held_modifiers(&self) -> ModifierSet`、`is_held(&self, Key) -> bool`、`resync(&mut self, &PressedKeys)`、`stop(&mut self)` | F1 の `recognize`・`on_mouse`・`held_modifiers`・`resync`・`stop`。KEY-R-2, KEY-R-4〜KEY-R-12, KEY-R-15, KEY-R-18, KEY-R-19, KEY-INV-3, KEY-INV-5〜KEY-INV-9, KEY-INV-11, KEY-INV-14 |
| | `KeyStroke`、`KeyAction`、`label(&KeyStroke, Option<HoldSeconds>) -> String` | F1 の `KeyStroke`・`KeyAction`・`label`。KEY-R-1, KEY-R-14, KEY-INV-4 |
| `mouse`（F2） | `MouseState`（ボタンごとの `ButtonState` と `PendingClick`）：`apply(&mut self, MouseInput, ModifierSet, DoubleClickSpec) -> MouseOutcome`（ラベルの追加 ｜ ダブルクリックへの置き換え ｜ 押下中の解除 ｜ なし）、`on_pushed_out(ItemId)`、`resync(&PressedButtons)`、`stop()` | F2 の `apply`・`push_out`・`MouseDisplayState`。MOU-R-2, MOU-R-5, MOU-R-6, MOU-R-10, MOU-R-11, MOU-R-13, MOU-R-15, MOU-R-16, MOU-INV-1〜MOU-INV-3, MOU-INV-6, MOU-INV-9, MOU-INV-11, MOU-INV-12 |
| | `MouseInput`、`MouseButton`、`WheelDirection`、`MouseLabel`、`label_text(&MouseLabel) -> String` | F2 の型と `label_text`。MOU-R-1, MOU-R-12 |
| `control`（F3） | `AppState`：`apply(&mut self, Op, Entry) -> Vec<ControlEffect>`（設定ウィンドウを開く・前面に出す・閉じる、確認を出す・前面に出す・閉じる、終了）、`is_paused(&self) -> bool`、`tray_look(&self) -> TrayLook`。`Op`、`Entry` | F3 の `操作を適用する`・`一時停止する`・`再開する`・`表示停止かを返す`・`トレイアイコンを選ぶ`・`設定ウィンドウを開く/閉じる`・`終了を確かめる/取り消す`。APP-R-4〜APP-R-11, APP-R-16, APP-INV-4, APP-INV-5, APP-INV-7, APP-INV-10〜APP-INV-14 |
| `appearance`（F4） | `AppearanceSettings`（`Default` が既定値。APR-R-21 の `reset_to_default`）、値の型（`TextSize` など。範囲外の値は作れない）と `validate_*`、`Placement`・`MonitorRef`・`Anchor`・`Offset`、`Layout`、`HoldStyle`・`HoldThreshold`、`MonitorLayout`、`Size`・`Rect` | F4 の型と `validate`・`reset_to_default`・`hold_style`。APR-R-1, APR-R-2, APR-R-21, APR-R-29, APR-R-30, APR-INV-1, APR-INV-5 |
| | `arrange(Layout, Anchor, &[Size], work_width) -> Arranged`、`resolve_placement(&Placement, &MonitorLayout, Size) -> Rect`、`placement_from_drag(Rect, &MonitorLayout) -> Placement`、`opacity_at(held: bool, elapsed: Span, DisplayDuration, FadeDuration) -> f32` | F4 の `arrange`・`resolve_placement`・`placement_from_drag`・`opacity_at`。APR-R-3〜APR-R-10, APR-R-15〜APR-R-17, APR-R-32〜APR-R-34, APR-INV-3, APR-INV-12, APR-INV-13 |
| `grouping`（F5、R2） | `Grouper`（`GrouperState`）：`feed(&mut self, KeyInput) -> Vec<ConfirmedGroup>`、`tick(&mut self, now, is_held) -> Vec<ConfirmedGroup>`、`set_enabled(&mut self, GroupingSetting) -> Vec<ConfirmedGroup>`、`enter_stop()`、`leave_stop()`。`KeyInput`、`Group`、`ConfirmedGroup`、`GroupingSetting`、`render(&Group, Option<HoldSeconds>) -> String` | F5 の `feed`・`tick`・`set_enabled`・`enter_stop`/`leave_stop`・`render`・`classify`（内部）。`display_start` は表示列の `Held` と `release` で、`discard` は値の破棄で実現する。GRP-R-1〜GRP-R-18, GRP-INV-1〜GRP-INV-7, GRP-INV-10〜GRP-INV-13 |
| `privacy`（F6、R3） | `HiddenState`：`toggle_manual()`、`on_focus(FocusInfo, &AutoDetect)`、`set_auto_detect(AutoDetect, FocusInfo)`、`is_shown() -> bool`。`Hotkey`、`HotkeyRegistration`、`is_hotkey(&KeyEvent, &Hotkey) -> bool`、`PrivacySettings` | F6 の `手動を切り替える`・`フォーカス変化を反映する`・`自動検出を切り替える`・`表示中か`・`ホットキーか判定する`。PRV-INV-1, PRV-INV-5, PRV-INV-7, PRV-INV-9 |

### 5.2 jockey-app

Shell から見える唯一の窓口。Shell が要る domain の型（`KeyEvent`・`MouseInput`・`Millis`・`MonitorLayout` など）は、ここが `pub use` で出す。

| 公開するもの（関数の形） | 要件 |
|---|---|
| `Engine::new(Settings, now) -> (Engine, Vec<Effect>)`：常に表示中で始まる。F6 の手動非表示はオフで始まる。押下の取り直し待ち（`ResyncState::Awaiting { since: now }`。下の `stop_flow`）で始まり、初期の `Effect` の列として `RequestPressedSnapshot` を返す。R3 では `RegisterHotkey(Hotkey)`（既定または保存済みのホットキー）も返す。`SystemInfo` は受け取らず、起動の順序（8 節）で最初に `Event::System` として渡す | APP-R-2, APP-INV-15, APR-R-22, PRV-R-24, PRV-R-26, OV-R-7, KEY-R-18, MOU-R-13 |
| `Engine::handle(&mut self, Event, now) -> Vec<Effect>`：状態を変える唯一の入口。I/O をしない | 各機能のルール。下の振り分け |
| `Engine::frame(&self, now) -> Frame`：描画モデル。`Frame { visible, items: Vec<ItemView { text, opacity }>, layout, style }`。`text` は秒数を含む表記（`label`・`label_text`・`render` の結果）。表示停止中は `visible = false` で `items` は空 | OV-R-1, OV-R-2, OV-R-9, APR-R-15, APR-R-16, APR-R-18, APR-R-28, APR-INV-10, APP-INV-6, PRV-R-15 |
| `Engine::next_deadline(&self, now) -> Option<Millis>`：次に状態か見た目が変わる時刻。何も動かないときは `None` | NFR-2, APR-R-16（7 節） |
| `Event`：`Key(KeyEvent)`、`Mouse(MouseInput)`、`Pressed(PressedSnapshot)`（`PressedSnapshot { keys: PressedKeys, buttons: PressedButtons, at: Millis }`。`at` は入力スレッドが一覧を作った時刻で、`clock` と同じ時計）、`Ui(UiCommand)`（トレイ・設定ウィンドウ・確認からの操作と `Draft` の編集）、`SaveDone(Result)`、`SecondInstance`、`System(SystemInfo)`、`Tick`。R3 で `Hotkey`、`HotkeyRegistered(Result)`、`Focus(FocusInfo)` を足す | — |
| `Effect`：`Redraw`、`SetTray(TrayLook)`、`ShowSettings`、`FocusSettings`、`CloseSettings`、`ShowExitConfirm`、`FocusExitConfirm`、`CloseExitConfirm`、`WriteSettings(String)`、`RequestPressedSnapshot`、`Notify(Notice)`、`Quit`。R3 で `RegisterHotkey(Hotkey)` を足す | — |
| `frame::place(&Frame, &[Size], &MonitorLayout) -> Placed`：描画が測った各項目の大きさから、`arrange` と `resolve_placement` で窓の矩形と各項目の位置を決める | APR-R-3〜APR-R-8, APR-R-17, APR-R-32〜APR-R-34, APR-INV-3, APR-INV-12, APR-INV-13 |
| `settings_doc::Settings`（`AppearanceSettings`、R2 で `GroupingSetting`、R3 で `PrivacySettings`）、`parse(&[u8]) -> (Settings, Vec<Warning>)`、`serialize(&Settings) -> String` | F4 の `load_settings`・`save_settings` の中身。APR-R-22〜APR-R-26, APR-R-31, APR-INV-2, APR-INV-7, APP-R-2（ADR-0008） |

`Engine::handle` の振り分け（`engine.rs` は振り分けと `Effect` を集めることだけをする。ARC-HC）。`engine` が呼ぶのは下の流れ（`flows`）と、描画のための `item`・`frame` だけで、domain の機能を直接呼ばない（10 節の検査）：

| Event | 呼ぶ流れ | 流れがすること |
|---|---|---|
| `Key` | `key_flow`（R3 では先に `privacy_flow`） | R3 では `privacy_flow` がホットキーに当たる入力かを `privacy::is_hotkey` で調べ、当たれば捨てると返し、`engine` は `key_flow` を呼ばない（PRV-INV-5）。`key_flow` は、表示停止中は捨てる（OV-R-2）。押下の取り直し待ち（`ResyncState::Awaiting`）の間は、押下（オートリピートを含む）も離しも捨て、`key::recognize` を呼ばない（OV-R-7、KEY-R-18。下の `Pressed` と `stop_flow`）。それ以外は `key::recognize` の `KeyAction` を表示列に反映する。R2 でまとめが有効なら `grouping::feed` の確定結果を表示列に渡す（分岐はここ 1 か所） |
| `Mouse` | `mouse_flow` | 表示停止中は捨てる（OV-R-2）。押下の取り直し待ちの間は、ボタンの押下も離しも捨て、`mouse::apply` を呼ばない（OV-R-7、MOU-R-13）。ホイールは押し続けるものではないので通す。それ以外は `key::on_mouse` で修飾キー単独の項目を消してから（KEY-R-10）、`key::held_modifiers` を添えて `mouse::apply` を呼び、表示列に反映する（Q-MOU-14）。押し出したラベルは `mouse::on_pushed_out` に返す（MOU-R-15） |
| `Ui`・`SecondInstance` | `control_flow`・`settings_flow` | `control::apply` で一時停止・設定ウィンドウ・終了の確認を変える。`Draft` の編集・プレビュー・保存は `settings_flow`（APR-R-18〜APR-R-21, APR-R-27, APR-INV-6） |
| `SaveDone` | `settings_flow` | 成功なら `EffectiveSettings` にし、失敗なら `Draft` を残して知らせる（APR-R-19, APR-R-20） |
| `Pressed` | `stop_flow`、続けて `key_flow`・`mouse_flow` | 起動・表示停止の解除・キューのあふれのときの押下の取り直し（OV-R-7、KEY-R-18、MOU-R-13。ADR-0006）。まず `stop_flow` が一覧を使うかを決める：表示停止中なら捨てる（OV-R-2）。一覧の `at` が `ResyncState` の `since`（最後の起動・解除の時刻）より前なら、解除より前に頼んだ古い一覧なので捨てる。それ以外は使うと返し、`ResyncState` を `Synced { since }` にする（取り直し待ちを終える）。使うときだけ `engine` が `key_flow`・`mouse_flow` を呼び、`key::resync(&PressedKeys)`・`mouse::resync(&PressedButtons)` で追跡を OS の状態に合わせる：追跡していて一覧にないものは離したとみなし、一覧にあって追跡していないものは `SuppressedKeys`（ボタンは `Released` のまま）にする。表示中の項目は消さない |
| `System` | `mouse_flow`・`settings_flow` | `mouse_flow` は `Engine` が持つ `DoubleClickSpec` を差し替え、次のクリックから `mouse::apply` に渡す（MOU-R-16）。`settings_flow` は `Engine` が持つ `MonitorLayout` を差し替える。これは位置調整のドラッグを `placement_from_drag` で `Placement` にするときに使い（APR-R-9, APR-R-10）、位置調整中に表示先モニタが外れたら調整を取り消す（APR-R-7）。`Effect::Redraw` を返す |
| `Tick` | 各 flow | 表示列の時間を進め、R2 ではまとめの確定待ちを進める |
| `Hotkey`（R3） | `privacy_flow` | `HiddenState::toggle_manual` で手動非表示を切り替える（PRV-R-1） |
| `HotkeyRegistered`（R3） | `privacy_flow` | 登録の結果でホットキーの登録状態（`HotkeyRegistration`）を更新する。起動時の失敗は `未登録` にして知らせ（PRV-R-26）、変更の失敗は今の登録を保つ（PRV-R-18, PRV-INV-9） |
| `Focus`（R3） | `privacy_flow` | `HiddenState::on_focus` で自動非表示を決め直す（PRV-R-7, PRV-R-12） |
| （どの Event の後でも） | `stop_flow` | 前回の `StopState`（`Engine` の状態として持つ）と今の `StopState`（`control::is_paused` と、R3 では `HiddenState::is_shown` から作る）を `shared::transition` で比べ、前回の値を今の値にする。`Enter` なら全機能の `stop`（`key`・`mouse`、R2 の `grouping::enter_stop`）と `DisplayList::clear` をこの 1 か所で呼ぶ（OV-R-2）。`Leave` なら R2 の `grouping::leave_stop` を呼び、`ResyncState` を `Awaiting { since: now }`（取り直し待ち）にし、`Effect::RequestPressedSnapshot` を返す（OV-R-7、KEY-R-18、MOU-R-13、PRV-R-6） |

`engine` は、Event ごとの流れを呼んだ後に必ず `stop_flow` を呼ぶ。表示停止の規則は `stop_flow` だけが持ち、`engine` は呼ぶ順序だけを持つ（ARC-HC）。`Key` の `privacy_flow` と `Pressed` の `stop_flow` のように前段の流れが「捨てる／使う」を返すときは、`engine` はその値で次の流れを呼ぶかだけを決める。流れから流れは呼ばない（6 節）。`Engine` が持つ `MonitorLayout` は Shell の `system::snapshot` と同じ値で、Shell は描画のときも同じ値を `frame::place` に渡す。

押下の取り直し待ち（`ResyncState`。`Engine` の状態として持ち、状態を変えるのは `stop_flow` だけ。待ちの間に押下と離しを捨てるのは `key_flow`・`mouse_flow` で、`ResyncState` を読むだけ。`Engine::new` も初期値と初期の `RequestPressedSnapshot` を `stop_flow` から得る）：
- 表示停止の解除（`Leave`）と起動（`Engine::new`）で `Awaiting { since: now }` になり、`since` 以降に作った一覧の `Event::Pressed` が届くと `Synced { since }` に戻る。キューでその一覧より前にある入力は、解除の前や表示停止中に押されたものかもしれないので、`key_flow`・`mouse_flow` が押下も離しも捨てる。これがないと、表示停止中ずっと押していたキーのオートリピートが新しい押下として表示される（OV-R-7・KEY-R-18・PRV-R-6 に反する）。
- 離しも捨ててよい理由：`Awaiting` になるのは、起動直後か、`Enter` で `key::stop`・`mouse::stop` が追跡を空にした後（KEY-INV-11）なので、待ちの間に届く離しはすべて押下を受け取っていないキー・ボタンのものである。KEY-R-18・MOU-R-13（MOU-INV-9）はその離しで何も表示せず状態も変えないことを求める。
- 仕様書の型との対応：仕様書は `resync` を「起動時と表示停止の解除時に呼ぶ」とし、解除の直後の `SuppressedKeys` を `resync` の結果とする（KEY-INV-11）。構成では、その時点の OS の状態は一覧が届くまで分からないので、`Awaiting` の間を「すべてのキーとボタンが `SuppressedKeys`（ボタンは押下を受け取っていない `Released`）にある」状態として扱い、KEY-INV-6・MOU-INV-9 の扱い（状態を変えず何も表示しない）を当てる。一覧が届いたら `key::resync`・`mouse::resync` を呼び、それ以後は仕様書のとおり一覧で決まった `SuppressedKeys` で扱う。待ちの間に押して離したキー・ボタンは表示されない（OV-R-7 の側に倒す。待ちは入力スレッドの往復の間だけ）。
- 一覧が届かない場合：入力スレッドへの依頼が失敗したとき（ポストの失敗）と、一覧がキューのあふれで捨てられたときは、どちらもあふれと同じ「取りこぼした」を立て、`event_loop` がキューを空にした後で頼み直す（ADR-0006 の 5）。`since` 以降に作った一覧ならどれでも待ちを終えるので、頼み直しの一覧で終わる（あふれのときの一覧も同じ規則で使う・捨てるが決まる）。`since` との比較は `GetTickCount64` の分解能（10〜16 ms）の中では古い一覧を見分けられないが、それが起きるのは一覧を待つ間に表示停止に入って同じ刻みの中で解除したときだけである〔推論〕。入力スレッドが起動の後に止まった場合は、待ちが続いても、そもそも入力が届かないので表示は変わらない（その検出と知らせ方は ADR-0006 の未解決 4）。

### 5.3 jockey（Shell）の境界

関数の形だけを決める。中身の方式は各 ADR に従う。

| モジュール | 公開するもの（関数の形） | 守るもの |
|---|---|---|
| `input` | `start(sink: InputSink) -> Result<InputGuard>`：入力スレッドを作り、Raw Input の受け取りを始める。失敗したら呼び出し側が APP-R-3 で知らせて終わる。`request_pressed_snapshot(&InputGuard)`：OS 上で押されているキー・ボタンの一覧を入力スレッドに作らせ、`Event::Pressed` として同じキューに積ませる（入力イベントとの順序を保つ。一覧を作った時刻を `at` に入れる。ADR-0006） | OS の通知を `KeyEvent`・`MouseInput` に変える（文字 `ch` の解決、左右の入れ替えを主・副に直す OV-R-12、F2 の `classify`）。入力を止めない・変えない（KEY-R-16, KEY-INV-12, MOU-INV-4）。ADR-0004、ADR-0006 |
| `overlay` | `create(&SystemInfo) -> Result<Overlay>`、`measure(&self, &Frame) -> Vec<Size>`、`draw(&mut self, &Frame, &Placed)`、`hide(&mut self)` | クリックを通し、フォーカスを奪わない（APR-INV-8）。何もないときは描かない（APR-R-16）。ADR-0005 |
| `settings_file` | `read() -> Option<Vec<u8>>`（ファイルがなければ `None`。何も書かない）、`write(&str) -> Result<()>`（一時ファイルから置き換える） | APR-R-20, APR-R-22, APR-INV-11。ADR-0008 |
| `instance` | `acquire() -> Acquired`（`First(InstanceGuard)` ｜ `AlreadyRunning`）、`notify_running()` | APP-R-4, APP-R-17, APP-INV-1。ADR-0009 |
| `tray` | `create(TrayLook) -> Result<Tray>`、`set_look(&mut self, TrayLook)`、トレイの再作成（`TaskbarCreated`）の受け取り | APP-R-1, APP-R-8, APP-R-13, APP-INV-2 |
| `settings_window`・`exit_confirm` | `open`・`focus`・`close`。操作は `Event::Ui` にしてメインスレッドで `Engine` に渡す | APP-R-9, APP-R-15, APP-R-16, APP-INV-5, APP-INV-12 |
| `system` | `snapshot() -> SystemInfo`（モニタの作業領域と DPI、ダブルクリックの時間と矩形）。`WM_DISPLAYCHANGE`・`WM_SETTINGCHANGE`・`WM_DPICHANGED` で取り直す | APR-R-6〜APR-R-8, MOU-R-16。ADR-0007 |
| `clock` | `now() -> Millis`。入力のイベント時刻と同じ時計を、巻き戻らない 64 ビットの ms にする | OV-R-5（2 つの時計を混ぜない） |

`tray` のウィンドウは、`TaskbarCreated` がブロードキャストで届くよう、表示しないトップレベルウィンドウにする（メッセージ専用ウィンドウはブロードキャストを受けない）。

## 6. 依存の向き

```
jockey（bin：Ui と Shell） ──→ jockey-app（Application） ──→ jockey-domain（Domain）
        └──→ windows（外部）
```

- クレートの向きは上の一方向だけ。逆向きと循環は Cargo が拒む。`jockey` は `jockey-domain` を依存に書かない。
- `jockey-domain` の中：各機能（`key`・`mouse`・`control`・`appearance`・`grouping`・`privacy`）が使ってよいのは `display` と `shared` だけ、`display` が使ってよいのは `shared` だけ。機能どうしは参照しない。いまの案で実際に使うのは、`mouse` → `display`（`ItemId`）・`shared`、`key`・`appearance`・`grouping`・`privacy` → `shared`。
- `jockey-app` の中：`engine` → `flows`・`item`・`frame`。流れ（`flows` の各モジュール）どうしは呼ばない。流れを呼ぶ順序と、前段の流れの結果で次を呼ぶかは `engine` が持つ（5.2 節）。`flows` → `item`・`frame`・`settings_doc` と domain の各モジュール。`item` → domain の `key`・`mouse`・`grouping`・`shared`（中身の型と表記の関数）。`frame` → `item` と domain の `appearance`・`display`・`shared`。`settings_doc` → domain の `appearance`・`grouping`・`privacy`。
- `jockey` の中：`main` → `instance`・`event_loop`。`event_loop` → ほかのすべての Shell モジュールと `Engine`。Shell のモジュールどうしは互いを呼ばない（`event_loop` が束ねる）。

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
        LOOP->>ENG: handle(event, event.at)。時刻を持たない Ui・SaveDone・SecondInstance・System などは now
        ENG-->>LOOP: Effect の列
        LOOP->>LOOP: Effect を実行（トレイ・ウィンドウ・保存など）
    end
    LOOP->>ENG: frame(now)
    ENG-->>LOOP: Frame
    LOOP->>OV: measure → frame::place → draw
    LOOP->>ENG: next_deadline(now)
    ENG-->>LOOP: Some(期限) なら SetTimer、None なら KillTimer
    Note over LOOP: 期限に WM_TIMER → handle(Tick, now) → 同じく描画とタイマーの更新
```

タイマーは次の期限があるときだけ動かす（NFR-2）。`next_deadline` が返す期限：

| 期限 | 要件 |
|---|---|
| 長押しの秒数を出し始める時刻と、その後の 0.1 秒ごとの更新（押下中の項目があるときだけ） | OV-R-5, KEY-R-11 |
| 表示時間の終わり（フェードの始まり） | OV-R-3, OV-R-4, APR-R-15 |
| フェード中の描画の間隔（フェード中の項目があるときだけ） | APR-R-15, APR-R-16 |
| まとめの確定待ちの終わり（R2） | GRP-R-3, GRP-R-8 |

ダブルクリックの 1 回目の記録（`PendingClick`）が古くなることは、次のクリックのときに時刻を比べて判定する。表示が変わらないので、そのためにタイマーで起きない。表示列が空で押下中のものもなければ `None` になり、メインスレッドは次の入力か操作まで眠る（APR-R-16）。

## 8. スレッドとキュー

詳細は ADR-0006。構成として守る約束：

- 入力スレッド：メッセージ専用ウィンドウで `WM_INPUT` を受け、マウスの移動だけのイベントは捨て、変換したイベント（文字 `ch` の解決を含む）をキューに積んでメインスレッドを起こす。メインスレッドから頼まれたら、OS 上の押下の一覧を作って `Event::Pressed` として同じキューに積む。ほかの処理（描画・`Engine`・ファイル）をしない。
- メインスレッド：メッセージループ、`Engine`、描画、トレイ、設定ウィンドウ、確認、設定ファイルの入出力。`Engine` と domain のすべての状態はメインスレッドだけが持つ。domain と app は `no_std` なのでロックを持たない（持てない）。
- メインスレッドは JocKey 固有のクラス名のメッセージ専用ウィンドウを持ち、入力スレッドからの起床と二重起動の知らせ（ADR-0009）を受ける。
- 時刻：キー・ボタンの時刻は OS のイベント時刻から作り、`Tick` の `now` も同じ時計（`clock`）から取る。
- キューは上限付きで、入力スレッドは待たない。あふれたらイベントを捨てて押下の一覧を取り直す（ADR-0006）。押下の一覧の依頼に失敗したときと、一覧そのものがあふれで捨てられたときも同じ道で頼み直す。
- 表示停止の解除と起動の後は、押下の一覧が届くまで `Engine` が取り直し待ちになり、キューで一覧より前にあるキー・ボタンの押下と離しを捨てる（OV-R-7、KEY-R-18、MOU-R-13、PRV-R-6。5.2 節）。

起動の順序（`main` → `event_loop`）：

1. `instance::acquire`。2 つ目ならここで終わる（9 節）。
2. `settings_file::read` → `settings_doc::parse`（9 節）。
3. `Engine::new(settings, clock::now())` で `Engine` と初期の `Effect` の列を得る。`Engine` は取り直し待ちで始まり、初期の列には `RequestPressedSnapshot` がある。R3 では `RegisterHotkey(Hotkey)` もあり、その実行の結果が `Event::HotkeyRegistered` として戻る（失敗なら PRV-R-26）。
4. `system::snapshot()` の `SystemInfo` を、最初のイベントとして `Engine::handle(Event::System(info), clock::now())` に渡し、返った `Effect` を初期の列に足す。`Engine::new` は `SystemInfo` を受け取らないので、`DoubleClickSpec` と `MonitorLayout` はこれで入る。キューの取り出しはまだ始めていないので、入力イベントはこれより後に処理される。同じ `SystemInfo` で `overlay::create` を呼ぶ。
5. `input::start` で入力スレッドを始める（失敗なら APP-R-3 で知らせて終わる）。
6. 初期の `Effect` の列を実行する。`RequestPressedSnapshot` は入力スレッドがないと頼めないので 5 の後に置く。一覧は 3 の時刻より後に作られるので、取り直し待ちを終える。
7. メッセージループに入る。

## 9. 設定ファイル・二重起動・痕跡

- 設定ファイル（ADR-0008）：起動時に `settings_file::read` → `settings_doc::parse` → `Engine::new` → `Event::System`（順序の全体は 8 節）。ファイルがなくても作らない（APR-R-22）。警告は `Effect::Notify` で知らせる（APR-R-23）。保存は `Effect::WriteSettings` → `settings_file::write`（同じフォルダの `jockey.ini.tmp` から置き換え）→ `Event::SaveDone`。
- 二重起動（ADR-0009）：`main` の最初に `instance::acquire`。2 つ目なら `notify_running` で知らせて、終了の確認を出さずに終わる（APP-R-4, APP-R-16）。1 つ目は `Event::SecondInstance` を `Engine` に渡す。
- 痕跡（NFR-4）：JocKey が書くのは exe のフォルダの `jockey.ini` と `jockey.ini.tmp` だけ。レジストリ・`%APPDATA%`・一時ファイルの置き場には書かない。レジストリの API（`Win32_System_Registry`）は `windows` の features に入れない（10 節）。Windows 自身の記録（トレイアイコンの履歴など）は Q-APP-11 で、トレイアイコンを GUID ではなく `uID` で登録して exe のパスと結び付く記録を減らす案を工程 3 で確かめる（E-MD-3）。

## 10. 境界を静的に守る方法

工程 3 で検査の入口（`cargo test-core` と検査のスクリプト）を用意し、ビルドのたびに回す。

| 確認項目 | 仕組み | いつ |
|---|---|---|
| ARC-MM：exe は 1 つ | `cargo metadata` で bin ターゲットが `jockey` の 1 つだけであることを確かめる | 検査のスクリプト |
| ARC-MM：公開範囲の外からモジュールの内部を参照しない | 機能のモジュールの中のファイルは非公開の `mod` にし、`mod.rs` の `pub use` だけを窓口にする（コンパイラが守る）。`[workspace.lints]` で `unreachable_pub = "deny"` | ビルド |
| ARC-MM／ARC-VS：Shell は app の窓口だけを使う | `crates/jockey/Cargo.toml` に `jockey-domain` を書かない（書かなければ名前を参照できない）。`cargo tree -p jockey --depth 1` が `jockey-app` と `windows` だけであることを確かめる | ビルド／検査のスクリプト |
| ARC-VS：循環がなく、Ui → App → Domain の一方向 | クレート間の循環は Cargo が拒む。向きは各 `Cargo.toml` の依存だけで決まる | ビルド |
| ARC-VS：Domain が Win32・外部・UI に依存しない | `jockey-domain` は依存なし、`jockey-app` は domain だけ。両方 `#![no_std]` と `#![forbid(unsafe_code)]`。`std::fs`・`std::net`・`std::thread`・`Instant::now` を書けないので、ファイル・ネットワーク・時計に触れない（NFR-3 と「時刻は引数」も構造で守る） | ビルド |
| ARC-VS：domain の中の機能どうしが独立 | `jockey-domain/tests/architecture.rs` が `src/<module>/**/*.rs` の `use crate::…` を読み、6 節で許した依存以外があれば失敗する | `cargo test-core` |
| ARC-HC：上位は流れだけ | `jockey-app/tests/architecture.rs` が、`engine.rs` は `flows`・`item`・`frame` だけを使い domain の機能を直接使わないことを確かめる（表示停止に入る・抜けるときの処理も `flows::stop_flow` に置く）。`event_loop.rs` と `engine.rs` に状態の規則を書かないことはレビューで見る（関数の長さは `clippy::too_many_lines` で目安を出す） | `cargo test-core`／レビュー |
| ARC-SOLID：実装が 1 つの抽象がない | `rg -n '^\s*(pub(\(.*\))?\s+)?trait\s' crates/` の結果を、ADR に書いた trait の一覧と突き合わせる。いまは 0 個 | 検査のスクリプト |
| ARC-C4：図が構成と一致する | 図のノード名をクレート名・モジュール名と同じにする。`cargo tree` と `crates/*/src` のモジュールの一覧を図と照らす | レビュー |
| NFR-3／NFR-4：外に書かない・送らない | `windows` の features を使う API だけに絞る（`Win32_System_Registry`・`Win32_Networking_*` を入れない）。`clippy.toml` の `disallowed-methods`・`disallowed-types` で `std::fs`・`std::net`・`std::env::temp_dir` を禁じる（ファイルは `settings_file` が Win32 で扱う）。ファイルの API（`Win32::Storage::FileSystem`）を使うのが `settings_file.rs` だけであることを `rg` で確かめる。`clippy::print_stdout`・`print_stderr`・`dbg_macro` を deny にして、入力内容がログに出る道をふさぐ | ビルド（clippy）／検査のスクリプト |

`ws2_32.dll` は Rust の std が取り込むので、取り込む DLL の一覧では「ネットワークを使わない」を示せない（ADR-0002）。上の禁止で守る。

## 11. 要件の未決が閉じる場所

未決の疑問の答えで変わるのは、下の場所だけになるようにした。

| 疑問 | 変わる場所 |
|---|---|
| Q-3（一時停止と非表示を同じ状態にするか） | `shared::StopState` の合成と、`control_flow`・`privacy_flow`。表示停止に入る・抜けるときの処理は `stop_flow` の 1 か所のまま |
| Q-6（秒数を出し始めるまでの時間と表記） | `appearance` の `HoldThreshold` の既定値と、`shared` の `HoldSeconds` の表記 |
| Q-APR-1（範囲と既定値） | `appearance` の値の型と `Default` |
| Q-APR-5（壊れた設定ファイルの扱い） | `settings_doc::parse` の警告と、`settings_file`（退避するならフォルダの中に限る。APR-INV-11） |
| Q-APR-6・Q-APR-10・Q-APP-4（保存のタイミング） | `settings_flow` |
| Q-APR-9・Q-KEY-14（同時表示数と、横での上限） | `DisplayList` の上限（実行時の値）と、`Settings` の項目 |
| Q-APR-11（一時停止中のプレビュー） | `settings_flow` と `frame`（表示停止中の扱い） |
| Q-APR-14〜Q-APR-17（横の見せ方・向き・幅） | `appearance::arrange` と `overlay` の描き方 |
| Q-KEY-5・Q-KEY-6・Q-KEY-13 | `key` の中 |
| Q-KEY-7（日本語キーボードの表記） | `key::label` の表 |
| Q-KEY-8・Q-MOU-10（離す通知の取りこぼし） | `input`（OS の押下状態の読み取り）と、`Event::Pressed` を受ける `key_flow`・`mouse_flow` |
| Q-KEY-11（文字を決める配列） | `input` の文字の解決（`KeyEvent.ch`） |
| Q-MOU-2〜Q-MOU-5・Q-MOU-13 | `mouse` の中（Q-MOU-3・Q-MOU-4 を採るなら `overlay` と `Frame` に描くものが増える） |
| Q-MOU-11（JocKey 自身のウィンドウへのクリック） | `mouse_flow` か `input`（前面のウィンドウを見て捨てる） |
| Q-APP-6・Q-APP-8・Q-APP-10 | `tray` と `control` |
| Q-APP-9（設定ウィンドウが映ること） | `settings_window`・`exit_confirm` |
| Q-APP-11（Windows 自身の記録） | `tray` の登録のしかた（9 節） |
| Q-GRP-1〜Q-GRP-9・Q-GRP-12〜Q-GRP-17 | `grouping` の中と、`key_flow` の分岐 |
| Q-GRP-10（破棄するときにゼロで埋めるか） | 埋めるなら、domain の文字列を破棄時に埋める自前の型にする |
| Q-PRV-1〜Q-PRV-12 | `privacy`・`privacy_flow`・`hotkey`・`focus`（Q-PRV-7 は `settings_doc` も） |

## 12. 工程 3 で確かめる実験

実機の Windows 10・11（JIS 配列と Microsoft IME、US 配列）で、小さな使い捨ての exe で確かめる。合格の目安と落ちたときの対応は、各 ADR の表が正である。ここでは一覧だけを持つ。

| ID | 確かめること | 正 |
|---|---|---|
| E-IN-1 | メッセージ専用ウィンドウに `RIDEV_INPUTSINK` で登録して、他のアプリが前面のときに `WM_INPUT` が届くか | [ADR-0004](../adr/0004-input-raw-input.md) |
| E-IN-2 | `WM_INPUT` の `GetMessageTime` が押した時刻か（受け取る側が遅れても引きずられないか） | ADR-0004 |
| E-IN-3 | 配列・Caps Lock・Shift ごとに `ToUnicodeEx`（状態を変えない指定）が正しい文字を返し、前面のアプリのデッドキーを壊さないか | ADR-0004 |
| E-IN-4 | X1・X2・横ホイール、押した位置、左右の入れ替え、自前のダブルクリック判定が Windows と一致するか | ADR-0004 |
| E-IN-5 | プログラムが送った入力とキー割り当てツールの入力が、割り当て後のキーとして届くか（OV-R-11） | ADR-0004 |
| E-IN-6 | 管理者として動くアプリが前面のときに届くか、そこで離したキーを取り直せるか（OV-R-10、Q-KEY-8）。予備の案の低レベルフック | ADR-0004 |
| E-IN-7 | マウスを速く動かし続けたときの CPU と、他のアプリのカーソルの遅れ | ADR-0004 |
| E-RD-1 | `d2d1.dll`・`dwrite.dll` を gnu ターゲットでリンクして起動できるか、exe の増分 | [ADR-0005](../adr/0005-overlay-rendering.md) |
| E-RD-2 | 角丸の背景・日本語・カラー絵文字が縁のにじみなく描けるか | ADR-0005 |
| E-RD-3 | クリックの透過、フォーカスを奪わないこと、タスクバー・Alt+Tab に出ないこと、位置調整モードのドラッグ | ADR-0005 |
| E-RD-4 | フェード中・長押し中の CPU と、何もないときに起きないこと | ADR-0005 |
| E-RD-5 | OBS のキャプチャに映るか、全画面のアプリの上に出るか | ADR-0005 |
| E-RD-6（任意） | DirectComposition でクリックの透過と表示が両立するか | ADR-0005 |
| E-TH-1 | メインスレッドがメニュー・モーダルなループの中でも、入力スレッドからの起床が配られ表示が続くか | [ADR-0006](../adr/0006-threads-and-event-queue.md) |
| E-TH-2 | キューのあふれ方と、取り直しの後に押下が残らないこと | ADR-0006 |
| E-TH-3 | `GetMessageTime` と `GetTickCount64` から作った時刻が一致するか | ADR-0006 |
| E-TH-4 | 何もないときに両スレッドが起きないか | ADR-0006 |
| E-DPI-1 | devShell の `windres` で埋め込んだマニフェストで PerMonitorV2 が効くか | [ADR-0007](../adr/0007-dpi-awareness.md) |
| E-DPI-2 | DPI の混在するモニタの間で表示先を変えて、ぼやけず同じ大きさに見えるか | ADR-0007 |
| E-DPI-3（欠番） | NFR-5 の下限を 1703 に上げ、確かめる対象（1607 での PerMonitor v1 への切り替え）がなくなったので取り下げた | ADR-0007 |

構成・設定ファイル・二重起動の実験（この文書と ADR-0003・ADR-0008・ADR-0009 の分）：

| ID | 確かめること | 合格の目安 | 落ちたら |
|---|---|---|---|
| E-MD-1 | devShell で `cargo test-core`（`--target x86_64-unknown-linux-gnu`）が通るか（ホスト向けの std とリンカがあるか） | 通る | flake の devShell にホスト向けの target とリンカを足す（ADR-0002） |
| E-MD-2 | 終了の確認をモードレスのウィンドウにして、確認中もトレイメニューからの一時停止・再開と設定ウィンドウの開閉ができるか | APP-R-16 のとおりに動く | 確認の作りを見直す |
| E-MD-3 | トレイアイコンを `uID` で登録したときと GUID で登録したときに、Windows がレジストリに残す記録の違い | 結果を記録する（Q-APP-11 の材料） | — |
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


<p align="center">
  <img src="assets/icon/jockey-logo.svg" width="240" alt="JocKey">
</p>

<p align="center">
  押したキーとマウスの操作を画面に表示する Windows 用のツールです。<br>
  録画・配信・発表で、いま何を操作したかを見ている人に伝えられます。
</p>

<p align="center">
  <a href="https://github.com/nnna1224/jockey/releases/latest"><img src="https://img.shields.io/github/v/release/nnna1224/jockey?label=release&color=89685F" alt="最新リリース"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2011%20(x64)-0078D4" alt="Windows 11 (x64)">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2E8B57" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/made%20with-Rust-B7410E?logo=rust&logoColor=white" alt="Rust">
</p>

<p align="center">
  <a href="#ダウンロード">ダウンロード</a> ·
  <a href="#使い方">使い方</a> ·
  <a href="#設定">設定</a> ·
  <a href="#制約">制約</a> ·
  <a href="#ビルド">ビルド</a>
</p>

<br>

<p align="center">
  <img src="assets/readme/demo.gif" width="800" alt="Windows 11 のメモ帳で hello world! と打ち、Shift + ↑ で選んで Ctrl + C でコピーし、↓ を長押しする様子。画面の右下に、押したキーが縦に並んで表示される"><br>
  <sub>Windows 11 のメモ帳の上で JocKey を動かしたところ。Used with permission from Microsoft.</sub>
</p>

<br>

## 特徴

| | |
|---|---|
| **速い** | 入力は読み取るだけで、止めたり遅らせたりしません。 |
| **軽い** | exe 1 つ（約 0.6 MB）で動きます。ランタイムのインストールは要りません。何も操作していない間は CPU を使いません。 |
| **安全** | 入力した内容をファイルに残さず、ネットワークにも送りません。管理者の権限は求めません。 |
| **痕跡を残さない** | 書き込むのは exe と同じフォルダの設定ファイルだけです。フォルダを消せばアンインストールできます。 |

目標値と測定の結果は [品質特性のシナリオ](docs/quality.md) にあります。

## 表示するもの

| 操作 | 表示の例 |
|---|---|
| 文字キー | `a` `A` `!`（キーボードの配列と Caps Lock に従う） |
| そのほかのキー | `Enter` `F1` `←` `Space` `半角/全角` |
| ショートカット | `Ctrl + C` `Ctrl + Shift + S` |
| 修飾キーだけ | `Ctrl` `Win` |
| 長押し（1.0 秒から） | `→ 1.2秒` `Ctrl 1.0秒` |
| 長押し中の同時押し | `A + B` `Ctrl + A + B` |
| ウィンドウの切り替え | `Alt + Tab` `Win + Tab` |
| マウスのボタン | `左クリック` `右クリック` `中クリック` `戻る` `進む` `左ダブルクリック` |
| ホイール | `ホイール↑` `ホイール↓` `ホイール←` `ホイール→` |
| 修飾キー＋マウス | `Ctrl + 左クリック` |

- 項目は古いものから縦に並び、離してから 2 秒ほどで消えます。同時に出るのは 5 項目までです。
- 修飾キーは押した順によらず `Ctrl` → `Shift` → `Alt` → `Win` の順に並べます。
- カーソルの移動だけでは何も出ません。
- IME の変換の結果ではなく、押したキーを出します（`K` `A` と押すと「か」ではなく `k` `a`）。

詳しい規則は [キー入力の表示](docs/requirements/key-display.md) と [マウス操作の表示](docs/requirements/mouse-display.md) にあります。

## ダウンロード

1. [Releases](https://github.com/nnna1224/jockey/releases/latest) から `jockey-<版>-x64.zip`（例：`jockey-1.0.0-x64.zip`）をダウンロードします。中身は `jockey.exe`・`LICENSE`・`THIRD-PARTY-NOTICES.txt` です。
2. zip を展開して、好きなフォルダ（例：`C:\Tools\JocKey`）に置きます。インストーラーはありません。
3. `jockey.exe` をダブルクリックします。タスクトレイにアイコンが出れば起動しています。

> [!NOTE]
> exe にはコード署名をしていません。初めて起動するときに SmartScreen の警告（「Windows によって PC が保護されました」）が出たら、「詳細情報」→「実行」で起動できます。

> [!TIP]
> 設定は exe と同じフォルダに保存します。`C:\Program Files` のような書き込めないフォルダに置くと、設定を保存できません（表示には反映され、設定ウィンドウで知らせます）。

### 動作環境

- Windows 11（x64）

Windows 10 は確かめていないため、対象外です。

## 使い方

起動するとタスクトレイに常駐し、すぐに表示を始めます。操作はトレイのアイコンから行います。

| 操作 | できること |
|---|---|
| アイコンを右クリック | メニューを出す（**一時停止**・**設定**・**終了**） |
| アイコンをダブルクリック | 設定ウィンドウを開く |

- **一時停止**：選ぶたびに一時停止と再開が切り替わります。一時停止中は何も表示せず、アイコンが灰色になります。一時停止中の入力は、再開しても表示しません。起動したときは、いつも表示中から始まります。
- **終了**：確認が出るので、「終了」を選びます。
- 一時停止と終了は、設定ウィンドウからもできます。
- すでに動いているときにもう一度起動すると、新しい方はすぐに終わり、動いている方が設定ウィンドウを開きます。

### アンインストール

JocKey を終了してから、`jockey.exe` を置いたフォルダごと消します。レジストリや `%APPDATA%`、スタートアップなど、フォルダの外には何も書いていません。

> [!NOTE]
> Windows 自身が残す記録（通知領域のアイコンの設定、プログラムの実行の履歴など）は、フォルダを消しても残ります。

## 設定

<p align="center">
  <img src="assets/readme/settings.png" width="460" alt="JocKey の設定ウィンドウ：表示先のモニタ、表示する隅、文字サイズ、一時停止、終了と閉じるのボタン"><br>
  <sub>Used with permission from Microsoft.</sub>
</p>

設定ウィンドウで変えた値は、すぐに表示に反映され、その場で保存されます。保存のボタンはありません。

| 項目 | 選べる値 | 既定値 |
|---|---|---|
| 表示先のモニタ | 主モニタ、または接続中のモニタ | 主モニタ |
| 表示する隅 | 左上・右上・左下・右下 | 右下 |
| 文字サイズ | 8〜96 pt | 24 pt |

値の範囲と既定値は [F4 見た目と位置の設定](docs/requirements/appearance.md#値の範囲と既定値) が正です。

選んだモニタが外れているときは、主モニタに表示します。モニタが戻れば、元のモニタに戻ります。

<details>
<summary><b>設定ファイル <code>jockey.ini</code></b></summary>
<br>

設定は exe と同じフォルダの `jockey.ini` に保存します。設定ウィンドウで初めて値を変えたときに作られます。既定値のときの例：

```ini
[appearance]
monitor = primary
anchor = bottom-right
text_size = 24
```

- 設定ウィンドウから変えるためのファイルで、手で編集することは想定していません。保存のたびに作り直すので、書き足した注釈や項目は消えます。
- 壊れていて読めないときは、すべて既定値で起動して知らせます。壊れたファイルを勝手に上書きはしません。

形式は [ADR-0008](docs/adr/0008-settings-file-ini.md) が正です。

</details>

## 制約

> [!WARNING]
> **パスワードなど、見せたくない入力もそのまま表示されます。** 配信や録画の最中に見せたくないものを入力するときは、トレイのメニューから一時停止してください。

- **管理者として動いているアプリ**が前面にある間の入力は、表示されないことがあります（Windows の制約）。表示したいときは、JocKey も「管理者として実行」で起動してください。
- **Alt + Tab・Win + Tab** の `Tab` は、押したときではなく離したときに表示されます（Windows が先に受け取るため）。
- スクリーンキーボードやキーの割り当てを変えるツールなど、**プログラムが送った入力**も表示します（割り当てを変えたときは、変えた後のキー）。
- マウスの左右のボタンを入れ替えていても、普通のクリックは「左クリック」と表示します。
- 表示先のモニタは、Windows のディスプレイの番号で覚えています。番号が変わると、違うモニタに出ることがあります。そのときは設定ウィンドウで選び直してください。
- 起動したときにすでに押されていたキー・ボタンは、いったん離すまで表示しません。

## ビルド

WSL や Linux で、[Nix](https://nixos.org/)（flakes を有効にしたもの）を使って Windows 用の exe をクロスビルドします。Rust と MinGW は Nix が用意します。

```sh
git clone https://github.com/nnna1224/jockey.git
cd jockey
nix develop -c cargo build --release
```

exe は `target/x86_64-pc-windows-gnu/release/jockey.exe` にできます。

| コマンド | 内容 |
|---|---|
| `nix develop -c cargo test-core` | 表示の規則（`jockey-domain`・`jockey-app`）のテストを Linux で実行する |
| `nix develop -c tools/check-nfr.sh` | release の exe とソースを検査する（大きさ・依存・使う API など） |
| `nix develop -c tools/package-release.sh` | release の exe を作り、配る zip（`target/release-package/jockey-<版>-x64.zip`）と SHA-256 を作る |

リリースは、`Cargo.toml` の版と同じタグ（例：`v1.0.0`）を push すると、GitHub Actions がテストと検査をしてから zip を作り、Releases に公開します（[ADR-0011](docs/adr/0011-release-on-tag.md)）。

<details>
<summary><b>開発者向けの文書</b></summary>
<br>

文書の一覧は [`docs/`](docs/README.md) にあります。

- [要件](docs/requirements/overview.md)：機能ごとの仕様と、リリースの区切り
- [構成](docs/architecture/overview.md)：クレートとモジュールの分け方、処理の流れ
- [ADR](docs/architecture/overview.md#13-adr-の一覧)：設計の判断の理由と、採らなかった案
- [品質特性のシナリオ](docs/quality.md)：速さ・軽さ・安全の目標値と測定
- [要件とテストの対応表](docs/requirements/traceability.md)

</details>

## ライセンス

[MIT License](LICENSE) © 2026 nnna1224

アイコン・ロゴを含め、このリポジトリのファイルは MIT License の対象です。ただし、`assets/readme/` のスクリーンショットと GIF に写る Microsoft の製品の画面は MIT License の対象外で、権利は Microsoft にあります。

exe に含まれる第三者のソフトウェアのライセンスは [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) にあります。

Microsoft、Windows は Microsoft グループの企業の商標です。JocKey は Microsoft とは関係ありません。

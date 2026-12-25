# F1 キー入力の表示（R1）

全体像：[overview.md](overview.md)

押したキーと修飾キーの組み合わせを、画面に重ねて一定時間表示する。

## 目的とのつながり（REQ-IM）
| 提供物（ストーリー） | 期待する変化（overview） |
|---|---|
| S-KEY-1 通常キーの表示 | 録画作成者・配信者：操作を口頭で補足しなくても、何を押したかが見える |
| S-KEY-2 ショートカットの表示 | 発表者・講師：ショートカットを聴衆がその場で追える |
| S-KEY-3 修飾キー単独押しの表示 | 視聴者：修飾キーだけで起きる画面の変化（例：Win でスタートメニュー）のきっかけが分かる |
| S-KEY-4 長押し・オートリピートの扱い | 視聴者：長押しで表示があふれず、画面の変化ときっかけを結び付けられる |
| S-KEY-5 表示の消去と同時表示数 | 配信者：新しい操作が遅れずに見え、古い表示が画面を占めない |
| S-KEY-6 日本語キーボード固有キーの表示 | 視聴者：日本語環境の操作（半角/全角など）も他のキーと同じく見える |
| S-KEY-7 入力を遅らせず、残さず、送らない | 全員：NFR-1（速度）・NFR-3（安全）を満たしたまま使える |

## ストーリーマップ（REQ-SM）
活動：画面を見ている人に、キー操作を見せる

| ステップ | キーを押す | 表示される | 消える | 安心して使う |
|---|---|---|---|---|
| **R1（この仕様書）** | S-KEY-3, S-KEY-4, S-KEY-6 | S-KEY-1, S-KEY-2 | S-KEY-5 | S-KEY-7 |
| R2（F5 [input-grouping.md](input-grouping.md)） | — | 連続入力・文字入力のまとめ | — | — |
| R2（F4 [appearance.md](appearance.md)） | — | 見た目の設定 | 表示時間・位置の設定 | — |
| R3（F6 [privacy.md](privacy.md)） | — | — | — | 機密入力の非表示 |

### 他の仕様書との境界
- F5（R2）：R1 では 1 回の押下を 1 項目として表示し、連続入力や文字単位のまとめはしない。
- F4（R2）：R1 の表示時間・同時表示数・位置・見た目は固定の既定値とし、利用者は変えられない。既定値そのものは Q-KEY-1・Q-KEY-2 で確認する。
- F6（R3）：R1 ではパスワード入力も他の入力と同じく表示する（overview のとおり対策しない）。
- F3（R1）：一時停止の操作は F3 の担当。F1 は「一時停止中は表示しない」ことだけを守る（KEY-R-12）。

## ルールと具体例（REQ-EM）
表記の例は仮の表記で、記号・区切り・順序は Q-KEY-3・Q-KEY-4 で確認する。T は表示時間、N は同時表示数の上限（ともに未定）。

### S-KEY-1 通常キーの表示
- KEY-R-1：修飾キー以外のキーを押すと、そのキー名を 1 項目として表示する。
  - 例：`A` を押す → 「A」。`Enter` → 「Enter」。`F1` → 「F1」。`←` → 「←」。`Space` → 「Space」。
- KEY-R-2：キー名はキーボード上の文字を出すのではなく、キーそのものの名前で表す。IME の変換結果は表示しない（文字単位の表示は F5）。
  - 例：IME オンで `K` `A` を押す → 「K」「A」の 2 項目（「か」ではない）。
- KEY-R-3：同じキーを続けて押しても、押した回数だけ項目を追加する（まとめは F5）。
  - 例：`A` を 3 回押す → 「A」「A」「A」。

### S-KEY-2 ショートカットの表示
- KEY-R-4：修飾キー（Ctrl・Shift・Alt・Win）を押したまま通常キーを押すと、修飾キーと通常キーを 1 項目として表示する。
  - 例：Ctrl を押したまま `C` → 「Ctrl + C」。
- KEY-R-5：修飾キーの並び順は、押した順によらず一定にする。
  - 例：Shift → Ctrl → `S` の順でも、Ctrl → Shift → `S` の順でも、同じ「Ctrl + Shift + S」。
- KEY-R-6：修飾キーを押したまま別の通常キーを押すたびに、新しい項目を追加する。
  - 例：Ctrl を押したまま `C`、続けて `V` → 「Ctrl + C」「Ctrl + V」。

### S-KEY-3 修飾キー単独押しの表示
- KEY-R-7（暫定、Q-KEY-5）：修飾キーを押して、通常キーを押さずにすべて離したとき、その修飾キーを 1 項目として表示する。通常キーと組み合わせた修飾キーは、単独押しとしては表示しない。
  - 例：Win を押して離す → 「Win」。
  - 例：Ctrl を押したまま `C` を押して離す → 「Ctrl + C」だけ（「Ctrl」は出ない）。
  - 例：Ctrl と Shift を押して両方離す → 「Ctrl + Shift」。

### S-KEY-4 長押し・オートリピートの扱い
- KEY-R-8（暫定、Q-KEY-6）：キーを押し続けて起きるオートリピートは、新しい押下として数えず、項目を追加しない。押している間、その項目は消えない。
  - 例：`→` を 2 秒押し続ける → 「→」が 1 項目だけ表示され、離してから T 後に消え始める。
  - 例：Ctrl を押したまま `Z` を押し続ける → 「Ctrl + Z」1 項目。

### S-KEY-5 表示の消去と同時表示数
- KEY-R-9：項目は、キーを離してから T が経つとフェードアウトを始め、フェードアウトが終わると消える。
  - 例：`A` を押して離す → T の間「A」が表示され、その後フェードアウトして消える。
- KEY-R-10：同時に表示する項目は N 個までとし、超えたときは最も古い項目をすぐに消して新しい項目を表示する。新しい入力を待たせない（NFR-1）。
  - 例：N 個表示中に `B` を押す → 最も古い項目が消え、「B」が加わる。

### S-KEY-6 日本語キーボード固有キーの表示
- KEY-R-11：日本語キーボード固有のキーも、KEY-R-1 と同じく 1 項目として表示する。表記は Q-KEY-7 で確認する。
  - 例：`半角/全角` → 「半角/全角」。`変換` → 「変換」。`無変換` → 「無変換」。`カタカナ/ひらがな` → 「カタカナ/ひらがな」。

### S-KEY-7 入力を遅らせず、残さず、送らない
- KEY-R-12：一時停止中（F3）は、キーを押しても項目を追加しない。
- KEY-R-13：キー入力を読み取るだけで、止めたり変えたり遅らせたりしない。JocKey がどんな状態でも、押したキーは通常どおりアプリに届く（NFR-1）。
- KEY-R-14：押したキーやその表示を、ファイルに書かず、ネットワークに送らない。消えた項目の内容はメモリにも残さない（NFR-3）。
- KEY-R-15：JocKey が押下を受け取っていないキーの「離す」だけが届いても、何も表示しない。
  - 例：`A` を押したまま JocKey を起動し、`A` を離す → 何も表示しない。

## シナリオ（REQ-BDD）

```gherkin
Feature: キー入力の表示

  # KEY-R-1
  Scenario Outline: 通常キーを押すとキー名が表示される
    Given JocKey が動作中で一時停止していない
    When <キー> を押して離す
    Then 「<表示>」の項目が 1 つ追加される
    Examples:
      | キー  | 表示  |
      | A     | A     |
      | Enter | Enter |
      | Space | Space |
      | F1    | F1    |
      | ←     | ←     |

  # KEY-R-2
  Scenario: IME オンでも変換結果ではなくキーを表示する
    Given IME がオンになっている
    When K を押して離し、A を押して離す
    Then 「K」「A」の 2 項目が追加される
    And 「か」は表示されない

  # KEY-R-3（境界：同じキーの連続）
  Scenario: 同じキーを続けて押すと回数分表示される
    When A を 3 回押して離す
    Then 「A」の項目が 3 つ追加される

  # KEY-R-4
  Scenario: 修飾キーと通常キーを 1 項目で表示する
    When Ctrl を押したまま C を押し、両方離す
    Then 「Ctrl + C」の項目が 1 つだけ追加される

  # KEY-R-5（境界：押す順）
  Scenario Outline: 修飾キーの並びは押した順によらない
    When <順番> で押し、すべて離す
    Then 「Ctrl + Shift + S」の項目が 1 つ追加される
    Examples:
      | 順番                 |
      | Ctrl → Shift → S     |
      | Shift → Ctrl → S     |

  # KEY-R-6
  Scenario: 修飾キーを押したまま別のキーを押すと別の項目になる
    When Ctrl を押したまま C を押して離し、V を押して離し、Ctrl を離す
    Then 「Ctrl + C」「Ctrl + V」の 2 項目が追加される

  # KEY-R-7
  Scenario: 修飾キーだけを押して離すと修飾キーを表示する
    When Win を押して離す
    Then 「Win」の項目が 1 つ追加される

  # KEY-R-7（例外：組み合わせた修飾キーは単独として出さない）
  Scenario: 通常キーと組み合わせた修飾キーは単独では表示しない
    When Ctrl を押したまま C を押し、両方離す
    Then 「Ctrl」だけの項目は追加されない

  # KEY-R-7（境界：修飾キー同士）
  Scenario: 修飾キーを 2 つだけ押して離す
    When Ctrl と Shift を押し、両方離す
    Then 「Ctrl + Shift」の項目が 1 つ追加される

  # KEY-R-8
  Scenario: 長押しのオートリピートで項目が増えない
    When → を押し、オートリピートが続く間押し続ける
    Then 「→」の項目は 1 つだけである
    And 押している間、その項目は消え始めない

  # KEY-R-9
  Scenario: 離してから T 後に消え始める
    Given A を押して離した
    When 離してから T が経つ
    Then 「A」の項目はフェードアウトを始める
    And フェードアウトが終わると項目は消える

  # KEY-R-9（境界：T の直前）
  Scenario: T が経つ前は表示されたまま
    Given A を押して離した
    When 離してから T より短い時間が経つ
    Then 「A」の項目は表示されたままである

  # KEY-R-10（境界：上限ちょうど・超過）
  Scenario: 上限を超えると最も古い項目がすぐ消える
    Given 項目が N 個表示されている
    When B を押す
    Then 最も古い項目がすぐに消える
    And 「B」の項目が追加され、項目は N 個のままである

  # KEY-R-10（境界：フェードアウト中の項目も数える）
  Scenario: フェードアウト中の項目も上限に数える
    Given 項目が N 個あり、最も古い項目がフェードアウト中である
    When B を押す
    Then フェードアウト中の最も古い項目がすぐに消える

  # KEY-R-11
  Scenario Outline: 日本語キーボード固有キーを表示する
    When <キー> を押して離す
    Then 「<表示>」の項目が 1 つ追加される
    Examples:
      | キー              | 表示              |
      | 半角/全角         | 半角/全角         |
      | 変換              | 変換              |
      | 無変換            | 無変換            |
      | カタカナ/ひらがな | カタカナ/ひらがな |

  # KEY-R-12（例外：一時停止中）
  Scenario: 一時停止中は表示しない
    Given JocKey が一時停止している
    When A を押して離す
    Then 項目は追加されない

  # KEY-R-13
  Scenario: キー入力はアプリにそのまま届く
    Given メモ帳が前面にある
    When A を押して離す
    Then メモ帳に「a」が入力される
    And 「A」の項目が追加される

  # KEY-R-14
  Scenario: 入力内容を残さない・送らない
    Given 文字を入力して項目が表示され、すべて消えた
    When JocKey のファイル書き込みと通信を調べる
    Then 入力したキーを含むファイルの書き込みはない
    And ネットワークへの送信はない

  # KEY-R-15（例外：押下を受け取っていない離す）
  Scenario: 押下を受け取っていないキーの離すは無視する
    Given A を押したまま JocKey を起動した
    When A を離す
    Then 項目は追加されない
```

## 状態遷移（REQ-ST）

### 表示項目（DisplayItem）
```mermaid
stateDiagram-v2
    state "表示中" as Showing {
        state "押下中" as Held
        state "離した後" as Released
        [*] --> Held
        Held --> Released : キーを離す（KEY-R-8）
    }
    state "フェードアウト" as Fading
    state "消去" as Removed

    [*] --> Showing : 押下を認識して項目を追加（KEY-R-1, 4, 7）
    Released --> Fading : 離してから T 経過（KEY-R-9）
    Fading --> Removed : フェードアウト終了（KEY-R-9）
    Showing --> Removed : 上限超過で押し出し（KEY-R-10）
    Fading --> Removed : 上限超過で押し出し（KEY-R-10）
    Removed --> [*] : 内容を破棄（KEY-R-14）
```
- 修飾キー単独押しの項目（KEY-R-7）は離したときに追加するので、「離した後」から始まる（Q-KEY-5 の結論で変わる）。
- どの状態からも「消去」に至る道があり、「消去」は必ず終了する。押下中のまま離すイベントが届かない場合は Q-KEY-8 で扱う。

### 修飾キーの押下の追跡（ModifierTracker）
```mermaid
stateDiagram-v2
    state "待機" as Idle
    state "修飾キーのみ押下中" as ModOnly
    state "組み合わせ済み" as Combined

    [*] --> Idle : 起動
    Idle --> ModOnly : 修飾キーを押す
    ModOnly --> ModOnly : 別の修飾キーを押す
    ModOnly --> Combined : 通常キーを押す（KEY-R-4）
    Combined --> Combined : 通常キーを押す（KEY-R-6）
    ModOnly --> Idle : 修飾キーをすべて離す／単独押しを表示（KEY-R-7）
    Combined --> Idle : 修飾キーをすべて離す／単独押しは表示しない（KEY-R-7）
    Idle --> [*] : 終了
    ModOnly --> [*] : 終了
    Combined --> [*] : 終了
```

## ドメインモデル（REQ-DM）

### 型（名詞）
| 型 | 意味 |
|---|---|
| `Key` | 物理的なキー 1 つ。通常キー `MainKey` と修飾キー `Modifier` に分かれる |
| `Modifier` | Ctrl・Shift・Alt・Win のいずれか |
| `ModifierSet` | 同時に押されている修飾キーの集合 |
| `KeyEvent` | 1 回の入力イベント。`Key`・押す／離す・オートリピートかどうか・時刻 |
| `KeyStroke` | 表示の単位。`Combo(ModifierSet, MainKey)` または `ModifierOnly(ModifierSet)` |
| `KeyLabel` | `KeyStroke` を表す表示用の文字列 |
| `DisplayItem` | 画面の 1 項目。`KeyStroke`・`KeyLabel`・状態（上の状態遷移）・離した時刻 |
| `DisplayList` | 表示中の項目の並び（古い順）。上限 N を持つ |
| `ModifierTracker` | 修飾キーの押下の追跡（上の状態遷移） |

### 関数（動詞）
| 関数 | 入力 → 出力 | 対応するルール |
|---|---|---|
| `recognize` | `ModifierTracker`, `KeyEvent` → `ModifierTracker`, `Option<KeyStroke>` | KEY-R-4〜8, 15 |
| `label` | `KeyStroke` → `KeyLabel` | KEY-R-1, 2, 5, 11 |
| `push` | `DisplayList`, `DisplayItem` → `DisplayList` | KEY-R-3, 10 |
| `release` | `DisplayList`, `Key`, 時刻 → `DisplayList` | KEY-R-8, 9 |
| `tick` | `DisplayList`, 時刻 → `DisplayList` | KEY-R-9 |

### 不変条件
| ID | 不変条件 | ルール |
|---|---|---|
| KEY-INV-1 | `DisplayList` の項目数は常に N 以下 | KEY-R-10 |
| KEY-INV-2 | `ModifierSet` に同じ修飾キーは重複しない | KEY-R-4, 5 |
| KEY-INV-3 | `Combo` の `MainKey` は修飾キーではない。`ModifierOnly` の `ModifierSet` は空ではない | KEY-R-4, 7 |
| KEY-INV-4 | `label` は同じ `KeyStroke` に常に同じ `KeyLabel` を返す（押した順によらない） | KEY-R-5 |
| KEY-INV-5 | オートリピートの `KeyEvent` から `recognize` は `KeyStroke` を返さない | KEY-R-8 |
| KEY-INV-6 | 押下を受け取っていないキーの離すから `recognize` は `KeyStroke` を返さない | KEY-R-15 |
| KEY-INV-7 | `Combined` を経て待機に戻ったとき、`ModifierOnly` は生成しない | KEY-R-7 |
| KEY-INV-8 | 押下中の項目はフェードアウトも消去もしない（上限超過の押し出しを除く） | KEY-R-8, 10 |
| KEY-INV-9 | 一時停止中は `DisplayList` に項目が追加されない | KEY-R-12 |
| KEY-INV-10 | キー入力は止められず、変えられずにアプリへ届く | KEY-R-13 |
| KEY-INV-11 | `KeyEvent`・`KeyStroke`・`DisplayItem` はファイルにもネットワークにも出ない。消去された項目の内容は保持しない | KEY-R-14 |

## 未解決の疑問
- Q-KEY-1：表示時間 T と、フェードアウトにかける時間をいくつにするか（R1 の固定値。R2 で F4 から変えられるようにする想定）。
- Q-KEY-2：同時表示数の上限 N をいくつにするか。
- Q-KEY-3：修飾キーの表記を文字（Ctrl, Shift）にするか記号（⌃, ⇧）にするか。区切りを「+」にするか。左右の修飾キー（左 Shift／右 Shift）を区別するか。
- Q-KEY-4：修飾キーの並び順をどうするか（例：Ctrl → Shift → Alt → Win）。
- Q-KEY-5：修飾キー単独押しを、離したときに出すか（KEY-R-7 の暫定案）、押した瞬間に出すか。押した瞬間に出す場合、続けて通常キーを押したら「Ctrl」を「Ctrl + C」に置き換えるか。
- Q-KEY-6：オートリピートを 1 項目のまま維持するか（KEY-R-8 の暫定案）、回数を添えるか（例：「→ ×5」）、毎回追加するか。
- Q-KEY-7：日本語キーボード固有キーの表記（例：「半角/全角」か「全角」か、「カタカナ/ひらがな」か「かな」か）と、英数（CapsLock）キーの表記。
- Q-KEY-8：離すイベントが届かない場合（Win + L、Ctrl + Alt + Del などでセキュリティ画面に切り替わったとき）に、押下中の項目や修飾キーの追跡をどう戻すか。
- Q-KEY-9：Shift と記号・英字の組み合わせを「Shift + 1」と出すか、入力される文字「!」で出すか。Shift + 英字（「Shift + A」）を、ショートカットとして出すか。
- Q-KEY-10：管理者権限で動くアプリやセキュリティ画面への入力が表示できない場合、R1 の制限として受け入れるか。

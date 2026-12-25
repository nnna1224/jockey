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
- F4（R2）：R1 の表示時間は OV-R-4（値は Q-2）に従う。位置と見た目を R1 で変えられるようにするかは overview の Q-1 次第で、変えられない場合は既定値に固定する。同時表示数は R1 では固定とし、値は Q-KEY-1 で確認する。
- F6（R3）：R1 ではパスワード入力も他の入力と同じく表示する（overview のとおり対策しない）。
- F3（R1）・F6（R3）：表示停止（OV-R-1）に入れる・戻す操作は F3・F6 の担当。F1 は OV-R-2 を受けて起きること（KEY-R-15）と、解除時に押されたままのキーの扱い（KEY-R-18、OV-R-7）を守る。
- F2（R1）：F2 は、いま押されている修飾キーを F1 から読む（`held_modifiers`、KEY-R-10）。修飾キー＋マウス操作の扱いは OV-R-6 / Q-5 で決める。

## ルールと具体例（REQ-EM）
表記の例は仮の表記で、記号・区切り・順序は Q-KEY-2・Q-KEY-3 で確認する。「表示時間」は OV-R-3 の数え方による時間、N は同時表示数の上限（Q-KEY-1）。

### S-KEY-1 通常キーの表示
- KEY-R-1：修飾キー以外のキーを押すと、そのキー名を 1 項目として表示する。
  - 例：`A` を押す → 「A」。`Enter` → 「Enter」。`F1` → 「F1」。`←` → 「←」。`Space` → 「Space」。
- KEY-R-2：キー名はキーボード上の文字を出すのではなく、キーそのものの名前で表す。IME の変換結果は表示しない（文字単位の表示は F5）。
  - 例：IME オンで `K` `A` を押す → 「K」「A」の 2 項目（「か」ではない）。
- KEY-R-3：同じキーを続けて押しても、押した回数だけ項目を追加する（まとめは F5）。
  - 例：`A` を 3 回押す → 「A」「A」「A」。

### S-KEY-2 ショートカットの表示
- KEY-R-4：修飾キー（Ctrl・Shift・Alt・Win）を押したまま通常キーを押すと、通常キーを押した瞬間に押されている修飾キーと通常キーを 1 項目として表示する。ただし Shift だけを押したまま英字・数字・記号を押した場合も組み合わせ（例：「Shift + A」）として出すのは暫定案で、Q-KEY-9 で確認する。
  - 例：Ctrl を押したまま `C` → 「Ctrl + C」。
- KEY-R-5：修飾キーの並び順は、押した順によらず一定にする。
  - 例：Shift → Ctrl → `S` の順でも、Ctrl → Shift → `S` の順でも、同じ「Ctrl + Shift + S」。
- KEY-R-6：修飾キーを押したまま別の通常キーを押すたびに、新しい項目を追加する。
  - 例：Ctrl を押したまま `C`、続けて `V` → 「Ctrl + C」「Ctrl + V」。
- KEY-R-7（暫定、Q-KEY-6）：通常キーと組み合わせた後は、修飾キーを足しても一部を離しても、すべて離すまで組み合わせ済みのままとし、修飾キー単独の項目は出さない。次に通常キーを押したときは KEY-R-4 のとおり、その瞬間の修飾キーで組み合わせる。
  - 例：Ctrl を押したまま `C`、Ctrl を押したまま Shift を足して `V` → 「Ctrl + C」「Ctrl + Shift + V」。
  - 例：Ctrl + Shift を押したまま `S`、Shift だけ離して `P` → 「Ctrl + Shift + S」「Ctrl + P」。
  - 例：Ctrl を押したまま `C`、Shift を足し、通常キーを押さずにすべて離す → 「Ctrl + C」だけ（「Shift」は出ない）。

### S-KEY-3 修飾キー単独押しの表示
- KEY-R-8（暫定、Q-KEY-4）：修飾キーを押して、通常キーを押さずにすべて離したとき、修飾キーだけの 1 項目を表示する。通常キーと組み合わせた修飾キーは、単独押しとしては表示しない。
  - 例：Win を押して離す → 「Win」。
  - 例：Ctrl を押したまま `C` を押して離す → 「Ctrl + C」だけ（「Ctrl」は出ない）。
  - 例：Ctrl と Shift を押して両方離す → 「Ctrl + Shift」。
- KEY-R-9（暫定、Q-KEY-5）：修飾キーの一部だけを離しても項目は出さず、すべて離したときに、その間に押したすべての修飾キーを 1 項目として表示する。
  - 例：Ctrl と Shift を押し、Shift だけ離し、Ctrl を離す → 「Ctrl + Shift」（「Shift」「Ctrl」の 2 項目ではない）。
- KEY-R-10（暫定、OV-R-6 / Q-5）：マウス操作は修飾キーの追跡を変えない。F2 は、マウス操作の瞬間に押されている修飾キーを F1 から読む（`held_modifiers`）。修飾キーを押したままマウス操作をして修飾キーを離したとき、F1 は KEY-R-8 のとおり単独押しを表示する（F2 の表示と両方残る）。Q-5 で「置き換える」に決まった場合はこのルールを変える。
  - 例：Ctrl を押したまま左クリックし、Ctrl を離す → F1 は「Ctrl」を追加する（F2 は mouse-display.md のとおり「Ctrl + 左クリック」を出す）。

### S-KEY-4 長押し・オートリピートの扱い
- KEY-R-11（暫定、OV-R-5 / Q-4）：押下中のキーの押下が再び届いたもの（オートリピート）は新しい押下として数えず、OV-R-5 の暫定案のとおり項目も回数も増やさない。押している間、その項目は消え始めない（OV-R-3）。
  - 例：`→` を 2 秒押し続ける → 「→」が 1 項目だけ表示され、離してから表示時間が経つと消え始める。
  - 例：Ctrl を押したまま `Z` を押し続ける → 「Ctrl + Z」1 項目。

### S-KEY-5 表示の消去と同時表示数
- KEY-R-12：項目は、キーを離してから表示時間（数え方は OV-R-3、R1 の値は OV-R-4 / Q-2）が経つとフェードアウトを始め、フェードアウトが終わると消える。修飾キー単独押しの項目は追加した時点（すべて離した時点）から数える。
  - 例：`A` を押して離す → 表示時間の間「A」が表示され、その後フェードアウトして消える。
- KEY-R-13：同時に表示する項目は N 個までとし、超えたときは最も古い項目を（押下中・フェードアウト中でも）すぐに消して新しい項目を表示する。新しい入力を待たせない（NFR-1）。
  - 例：N - 1 個表示中に `B` を押す → 何も消えず、「B」が加わって N 個になる。
  - 例：N 個表示中に `B` を押す → 最も古い項目が消え、「B」が加わる。

### S-KEY-6 日本語キーボード固有キーの表示
- KEY-R-14：日本語キーボード固有のキーも、KEY-R-1 と同じく 1 項目として表示する。表記は Q-KEY-7 で確認する。
  - 例：`半角/全角` → 「半角/全角」。`変換` → 「変換」。`無変換` → 「無変換」。`カタカナ/ひらがな` → 「カタカナ/ひらがな」。

### S-KEY-7 入力を遅らせず、残さず、送らない
- KEY-R-15：表示停止（OV-R-1）に入ったとき、F1 は OV-R-2 を受けて、表示中の項目をすべて消去し、修飾キーの追跡（`ModifierTracker`）と押下中の通常キーの追跡（`HeldKeys`）を待機に戻す。表示停止中のキー入力は追跡にも表示にも使わない。
  - 例：「A」が表示されている間に表示停止に入る → 「A」はすぐに消える。
  - 例：表示停止中に `A` を押して離す → 何も表示しない。
  - 例：Ctrl を押したまま表示停止に入り、表示停止を解除してから Ctrl を離す → 何も表示しない（KEY-R-18）。
- KEY-R-16：キー入力を読み取るだけで、止めたり変えたり遅らせたりしない。JocKey がどんな状態でも、押したキーは通常どおりアプリに届く（NFR-1）。
- KEY-R-17：押したキーやその表示を、ファイルに書かず、ネットワークに送らない。消えた項目の内容はメモリにも残さない（NFR-3）。
- KEY-R-18：JocKey が押下を受け取っていないキーは、OV-R-7 を受けて、いったん離すまで表示にも追跡にも使わない。押しっぱなしでオートリピートの押下が届いても、離すだけが届いても、何も表示しない。
  - 例：`A` を押したまま JocKey を起動し、`A` を離す → 何も表示しない。
  - 例：`A` を押したまま JocKey を起動し、押し続ける（オートリピートが届く）→ 何も表示しない。離してからもう一度押すと「A」。

## シナリオ（REQ-BDD）

```gherkin
Feature: キー入力の表示

  Background:
    Given JocKey が動作中で表示停止していない

  # KEY-R-1
  Scenario Outline: 通常キーを押すとキー名が表示される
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

  # KEY-R-7（境界：組み合わせ済みで修飾キーを足す）
  Scenario: 組み合わせ後に足した修飾キーは次の組み合わせに入る
    When Ctrl を押したまま C を押して離し、Shift を足して V を押して離し、すべて離す
    Then 「Ctrl + C」「Ctrl + Shift + V」の 2 項目が追加される

  # KEY-R-7（境界：組み合わせ済みで一部を離す）
  Scenario: 組み合わせ後に一部を離すと残りの修飾キーで組み合わせる
    When Ctrl と Shift を押したまま S を押して離し、Shift だけ離して P を押して離し、Ctrl を離す
    Then 「Ctrl + Shift + S」「Ctrl + P」の 2 項目が追加される

  # KEY-R-7（例外：組み合わせ済みで足した修飾キーは単独として出さない）
  Scenario: 組み合わせ後に修飾キーを足して離しても単独押しは出ない
    When Ctrl を押したまま C を押して離し、Shift を足し、通常キーを押さずにすべて離す
    Then 「Ctrl + C」の項目だけが追加される

  # KEY-R-8
  Scenario: 修飾キーだけを押して離すと修飾キーを表示する
    When Win を押して離す
    Then 「Win」の項目が 1 つ追加される

  # KEY-R-8（例外：組み合わせた修飾キーは単独として出さない）
  Scenario: 通常キーと組み合わせた修飾キーは単独では表示しない
    When Ctrl を押したまま C を押し、両方離す
    Then 「Ctrl」だけの項目は追加されない

  # KEY-R-8（境界：修飾キー同士）
  Scenario: 修飾キーを 2 つだけ押して離す
    When Ctrl と Shift を押し、両方離す
    Then 「Ctrl + Shift」の項目が 1 つ追加される

  # KEY-R-9（境界：一部だけ先に離す）
  Scenario: 修飾キーの一部を先に離してもすべて離したときに 1 項目で出る
    When Ctrl と Shift を押し、Shift だけ離す
    Then 項目は追加されない
    When Ctrl を離す
    Then 「Ctrl + Shift」の項目が 1 つ追加される

  # KEY-R-10（境界：修飾キー＋マウス操作）
  Scenario: 修飾キーを押したままのマウス操作は修飾キーの追跡を変えない
    When Ctrl を押したまま左クリックする
    Then F2 が読む押下中の修飾キーは Ctrl である
    When Ctrl を離す
    Then F1 は「Ctrl」の項目を 1 つ追加する

  # KEY-R-11
  Scenario: 長押しのオートリピートで項目が増えない
    When → を押し、オートリピートが続く間押し続ける
    Then 「→」の項目は 1 つだけである
    And 押している間、その項目は消え始めない

  # KEY-R-12
  Scenario: 離してから表示時間が経つと消え始める
    Given A を押して離した
    When 離してから表示時間が経つ
    Then 「A」の項目はフェードアウトを始める
    And フェードアウトが終わると項目は消える

  # KEY-R-12（境界：表示時間の直前）
  Scenario: 表示時間が経つ前は表示されたまま
    Given A を押して離した
    When 離してから表示時間より短い時間が経つ
    Then 「A」の項目は表示されたままである

  # KEY-R-13（境界：上限ちょうど）
  Scenario: 上限ちょうどになるまでは何も消えない
    Given 項目が N - 1 個表示されている
    When B を押す
    Then 「B」の項目が追加され、項目は N 個になる
    And 消える項目はない

  # KEY-R-13（境界：上限超過）
  Scenario: 上限を超えると最も古い項目がすぐ消える
    Given 項目が N 個表示されている
    When B を押す
    Then 最も古い項目がすぐに消える
    And 「B」の項目が追加され、項目は N 個のままである

  # KEY-R-13（境界：フェードアウト中の項目も数える）
  Scenario: フェードアウト中の項目も上限に数える
    Given 項目が N 個あり、最も古い項目がフェードアウト中である
    When B を押す
    Then フェードアウト中の最も古い項目がすぐに消える

  # KEY-R-13, KEY-R-11（境界：押下中の項目の押し出し）
  Scenario: 押下中の項目も上限超過で押し出され、押し続けても戻らない
    Given → を押し続けていて、「→」が N 個の項目のうち最も古い
    When B を押す
    Then 押下中の「→」の項目がすぐに消える
    And → のオートリピートが続いても「→」の項目は追加されない
    And → を離しても項目は追加されない

  # KEY-R-14
  Scenario Outline: 日本語キーボード固有キーを表示する
    When <キー> を押して離す
    Then 「<表示>」の項目が 1 つ追加される
    Examples:
      | キー              | 表示              |
      | 半角/全角         | 半角/全角         |
      | 変換              | 変換              |
      | 無変換            | 無変換            |
      | カタカナ/ひらがな | カタカナ/ひらがな |

  # KEY-R-15（表示停止に入ったとき）
  Scenario: 表示停止に入るとすべての項目が消える
    Given 「A」の項目が表示され、→ を押し続けて「→」の項目が押下中である
    When 表示停止に入る
    Then すべての項目がすぐに消える

  # KEY-R-15（例外：表示停止中）
  Scenario: 表示停止中は表示しない
    Given JocKey が表示停止している
    When A を押して離す
    Then 項目は追加されない

  # KEY-R-15, KEY-R-18（境界：表示停止をまたいだ修飾キー）
  Scenario: 表示停止をまたいで押していた修飾キーは表示しない
    Given Ctrl を押したまま表示停止に入った
    When 表示停止を解除し、Ctrl を離す
    Then 項目は追加されない
    And F2 が読む押下中の修飾キーは空である

  # KEY-R-15, KEY-R-18（境界：表示停止中に押したキー）
  Scenario: 表示停止中に押し、解除後に離したキーは表示しない
    Given JocKey が表示停止している
    When A を押し、表示停止を解除してから A を離す
    Then 項目は追加されない

  # KEY-R-16
  Scenario: キー入力はアプリにそのまま届く
    Given メモ帳が前面にある
    When A を押して離す
    Then メモ帳に「a」が入力される
    And 「A」の項目が追加される

  # KEY-R-17
  Scenario: 入力内容を残さない・送らない
    Given 文字を入力して項目が表示され、すべて消えた
    When JocKey のファイル書き込みと通信を調べる
    Then 入力したキーを含むファイルの書き込みはない
    And ネットワークへの送信はない

  # KEY-R-18（例外：押下を受け取っていない離す）
  Scenario: 押下を受け取っていないキーの離すは無視する
    Given A を押したまま JocKey を起動した
    When A を離す
    Then 項目は追加されない

  # KEY-R-18（例外：押下を受け取っていないキーのオートリピート。OV-R-7）
  Scenario: 押下を受け取っていないキーのオートリピートは表示しない
    Given A を押したまま JocKey を起動した
    When A を押し続け、オートリピートの押下が届く
    Then 項目は追加されない
    When A を離してから、もう一度 A を押す
    Then 「A」の項目が追加される

  # KEY-R-15, KEY-R-18（境界：表示停止をまたいで押し続けたキー。OV-R-7）
  Scenario: 表示停止をまたいで押し続けたキーのオートリピートは表示しない
    Given A を押したまま表示停止に入った
    When 表示停止を解除し、A を押し続けてオートリピートの押下が届く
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
        Held --> Released : キーを離す（KEY-R-11, 12）
    }
    state "フェードアウト" as Fading
    state "消去" as Removed

    [*] --> Showing : 押下を認識して項目を追加（KEY-R-1, 4, 8）
    Released --> Fading : 表示時間が経過（KEY-R-12）
    Fading --> Removed : フェードアウト終了（KEY-R-12）
    Showing --> Removed : 上限超過で押し出し（KEY-R-13）／表示停止に入る（KEY-R-15）
    Fading --> Removed : 上限超過で押し出し（KEY-R-13）／表示停止に入る（KEY-R-15）
    Removed --> [*] : 内容を破棄（KEY-R-17）
```
- 修飾キー単独押しの項目（KEY-R-8）は離したときに追加するので、「離した後」から始まる（Q-KEY-4 の結論で変わる）。
- どの状態からも「消去」に至る道があり、「消去」は必ず終了する。押下中のまま離すイベントが届かない場合は Q-KEY-8 で扱う。

### 修飾キーの押下の追跡（ModifierTracker）
`held` はいま押されている修飾キー、`pressed` は待機を出てから押した修飾キーのすべて。
```mermaid
stateDiagram-v2
    state "待機" as Idle
    state "修飾キーのみ押下中（held, pressed）" as ModOnly
    state "組み合わせ済み（held）" as Combined

    [*] --> Idle : 起動
    Idle --> ModOnly : 修飾キーを押す
    ModOnly --> ModOnly : 修飾キーを押す／一部を離す（KEY-R-9）／マウス操作（KEY-R-10、変化なし）
    ModOnly --> Combined : 通常キーを押す（KEY-R-4）
    Combined --> Combined : 通常キーを押す（KEY-R-6）／修飾キーを押す・一部を離す（KEY-R-7）／マウス操作（KEY-R-10、変化なし）
    ModOnly --> Idle : 修飾キーをすべて離す／pressed を単独押しとして表示（KEY-R-8, 9）
    Combined --> Idle : 修飾キーをすべて離す／単独押しは表示しない（KEY-R-7, 8）
    ModOnly --> Idle : 表示停止に入る／何も表示しない（KEY-R-15）
    Combined --> Idle : 表示停止に入る／何も表示しない（KEY-R-15）
    Idle --> [*] : 終了
    ModOnly --> [*] : 終了
    Combined --> [*] : 終了
```
- 表示停止中は `KeyEvent` を `recognize` に渡さないので、待機のまま変わらない（KEY-R-15）。
- 押下中の通常キーの追跡（`HeldKeys`）は集合なので図にしない。押すと加わり、離すと除かれ、表示停止に入ると空になる（KEY-R-11, 15, 18）。
- `SuppressedKeys` にあるキーの入力は、どの状態でも状態を変えない（自己遷移で何も表示しない）。起動時と表示停止の解除時に `resync` で決まり、離されたキーから除かれる（KEY-R-18、OV-R-7）。

## ドメインモデル（REQ-DM）

### 型（名詞）
| 型 | 意味 |
|---|---|
| `Key` | 物理的なキー 1 つ。通常キー `MainKey` と修飾キー `Modifier` に分かれる |
| `Modifier` | Ctrl・Shift・Alt・Win のいずれか |
| `ModifierSet` | 修飾キーの集合。F2（mouse-display.md）が読む修飾キーの状態もこの型 |
| `KeyEvent` | 1 回の入力イベント。`Key`・押す／離す・時刻 |
| `KeyStroke` | 表示の単位。`Combo(ModifierSet, MainKey)` または `ModifierOnly(ModifierSet)` |
| `KeyLabel` | `KeyStroke` を表す表示用の文字列 |
| `DisplayItem` | 画面の 1 項目。`KeyStroke`・`KeyLabel`・状態（上の状態遷移）・離した時刻 |
| `DisplayList` | 表示中の項目の並び（古い順）。上限 N を持つ |
| `ModifierTracker` | 修飾キーの押下の追跡。`Idle` ｜ `ModOnly { held, pressed }` ｜ `Combined { held }`（上の状態遷移） |
| `HeldKeys` | 押下を受け取って、まだ離していない通常キーの集合 |
| `SuppressedKeys` | 押下を受け取っていないまま押され続けているキー（修飾キーを含む）の集合。起動時・表示停止の解除時に決まり、離されたキーから外れる（OV-R-7） |

### 関数（動詞）
| 関数 | 入力 → 出力 | 対応するルール |
|---|---|---|
| `recognize` | `ModifierTracker`, `HeldKeys`, `SuppressedKeys`, `KeyEvent` → `ModifierTracker`, `HeldKeys`, `SuppressedKeys`, `Option<KeyStroke>` | KEY-R-4〜9, 11, 18 |
| `resync` | その時点で OS 上で押されているキーの集合 → `SuppressedKeys`（起動時と表示停止の解除時に呼ぶ） | KEY-R-18 |
| `held_modifiers` | `ModifierTracker` → `ModifierSet`（`Idle` は空、それ以外は `held`） | KEY-R-10, 18 |
| `label` | `KeyStroke` → `KeyLabel` | KEY-R-1, 2, 5, 14 |
| `push` | `DisplayList`, `DisplayItem` → `DisplayList` | KEY-R-3, 13 |
| `release` | `DisplayList`, `Key`, 時刻 → `DisplayList` | KEY-R-11, 12 |
| `tick` | `DisplayList`, 時刻 → `DisplayList` | KEY-R-12 |
| `stop` | `DisplayList`, `ModifierTracker`, `HeldKeys` → 空の `DisplayList`, `Idle`, 空の `HeldKeys` | KEY-R-15 |

### 不変条件
| ID | 不変条件 | ルール |
|---|---|---|
| KEY-INV-1 | `DisplayList` の項目数は常に N 以下 | KEY-R-13 |
| KEY-INV-2 | `ModifierSet` に同じ修飾キーは重複しない | KEY-R-4, 5 |
| KEY-INV-3 | `Combo` の `MainKey` は修飾キーではない。`ModifierOnly` の `ModifierSet` は空ではない | KEY-R-4, 8 |
| KEY-INV-4 | `label` は同じ `KeyStroke` に常に同じ `KeyLabel` を返す（押した順によらない） | KEY-R-5 |
| KEY-INV-5 | `HeldKeys` にある通常キーの押下が再び届いても、`recognize` は `KeyStroke` を返さない | KEY-R-11 |
| KEY-INV-6 | `SuppressedKeys` にあるキーの押下（オートリピートを含む）と離すから、`recognize` は `KeyStroke` を返さず、`ModifierTracker`・`HeldKeys` も変えない。離すが届いたキーは `SuppressedKeys` から外れ、以後は通常どおり扱う | KEY-R-18 |
| KEY-INV-7 | `Combined` から待機に戻ったとき、`ModifierOnly` は生成しない | KEY-R-7, 8 |
| KEY-INV-8 | `ModOnly` では `held` ⊆ `pressed`。`ModOnly` から修飾キーをすべて離して待機に戻ったとき生成する `ModifierOnly` の集合は `pressed` | KEY-R-9 |
| KEY-INV-9 | `held_modifiers` は、押下を受け取って追跡している修飾キー（`SuppressedKeys` にあるものを除く）をちょうど返す（マウス操作では変わらない） | KEY-R-10, 18 |
| KEY-INV-10 | 押下中の項目はフェードアウトしない。消去されるのは上限超過の押し出しか表示停止のときだけ | KEY-R-11, 13, 15 |
| KEY-INV-11 | 表示停止中は、`DisplayList` が空、`ModifierTracker` が `Idle`、`HeldKeys` が空のまま。表示停止を解除した直後の `SuppressedKeys` は `resync` の結果である | KEY-R-15, 18 |
| KEY-INV-12 | キー入力は止められず、変えられずにアプリへ届く | KEY-R-16 |
| KEY-INV-13 | `KeyEvent`・`KeyStroke`・`DisplayItem` はファイルにもネットワークにも出ない。消去された項目の内容は保持しない | KEY-R-17 |

## 未解決の疑問
表示時間とフェードの長さは Q-2、オートリピートは Q-4、修飾キー＋マウス操作は Q-5（いずれも overview）で扱う。
- Q-KEY-1：同時表示数の上限 N をいくつにするか。
- Q-KEY-2：修飾キーの表記を文字（Ctrl, Shift）にするか記号（⌃, ⇧）にするか。区切りを「+」にするか。左右の修飾キー（左 Shift／右 Shift）を区別するか。
- Q-KEY-3：修飾キーの並び順をどうするか（例：Ctrl → Shift → Alt → Win）。
- Q-KEY-4：修飾キー単独押しを、離したときに出すか（KEY-R-8 の暫定案）、押した瞬間に出すか。押した瞬間に出す場合、続けて通常キーを押したら「Ctrl」を「Ctrl + C」に置き換えるか。
- Q-KEY-5：修飾キーの一部だけを先に離したとき（Ctrl + Shift → Shift を離す → Ctrl を離す）、押したすべてを 1 項目で出すか（KEY-R-9 の暫定案）、離した時点ごとに出すか、最後まで押していたものだけを出すか。
- Q-KEY-6：組み合わせ済みで修飾キーを足し、通常キーを押さずにすべて離したとき、足した修飾キーを単独押しとして出さない（KEY-R-7 の暫定案）でよいか。
- Q-KEY-7：日本語キーボード固有キーの表記（例：「半角/全角」か「全角」か、「カタカナ/ひらがな」か「かな」か）と、英数（CapsLock）キーの表記。
- Q-KEY-8：離すイベントが届かない場合（Win + L、Ctrl + Alt + Del などでセキュリティ画面に切り替わったとき）に、押下中の項目や修飾キーの追跡、`SuppressedKeys` をどう戻すか（取りこぼすと次の `resync` まで外れない）。
- Q-KEY-9：Shift と記号・英字の組み合わせを「Shift + 1」と出すか、入力される文字「!」で出すか。Shift + 英字（「Shift + A」）を、ショートカットとして出すか。
- Q-KEY-10：管理者権限で動くアプリやセキュリティ画面への入力が表示できない場合、R1 の制限として受け入れるか。

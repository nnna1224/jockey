# ADR-0004 キーボード・マウス入力の受け取り方：Raw Input（RIDEV_INPUTSINK）

## Status
Accepted（2026-12-25。工程 3 の実験 E-IN-1・E-IN-2・E-IN-3・E-IN-5 のどれかが「代替に切り替える条件」に当たったら、キーだけを WH_KEYBOARD_LL にする新しい ADR を書き、本 ADR を Superseded にする）

2026-12-26 追記：反復 1・2 の実機の確認で、E-IN-1 は合格（代替に切り替える条件に当たらない）、E-IN-5 は一部だけ確かめた（[構成](../architecture/overview.md) の 12 節）。E-IN-2・E-IN-3 と E-IN-5 の残りで条件を判定する。

2026-12-26 改訂（E-IN-8：Windows が先に取るキー）：
- 実験の結果（利用者の実機。Raw Input〔RIDEV_INPUTSINK〕と WH_KEYBOARD_LL で同時にキーを記録）：Alt を押したままの `Tab` と、Win を押したままの `Tab` は、押すが Raw Input に 1 回も届かず、離すだけが届いた（フックには押す・離すの両方が届いた）。最初の `Tab` の後の前面のウィンドウは `XamlExplorerHostIslandWindow`（切り替えの画面）。2 回目以降の `Tab` も同じ。Alt・Win 自体の押す・離すは Raw Input に届いた。
- 決定：キーを WH_KEYBOARD_LL に替えず、Raw Input のままにする（利用者の決定）。下の「代替に切り替える条件」には E-IN-8 を加えない。理由：
  - フックはシステム全体のキー入力を JocKey の応答の速さに縛る（NFR-1、KEY-R-16）。
  - タイムアウトすると黙って外され、配信中に気付けない。
  - キーの割り当てを変えるツール（同じく LL フックを使う）と組み合わせたときに、割り当て後のキーだけを表示すること（OV-R-11）を守れない。
  - キーロガーと同じ手法で、セキュリティソフトに疑われやすい（未解決 7）。
- 補い方：入力スレッドは押すのない離すも捨てずに `KeyEvent::up` として渡す（変更なし）。Domain（F1 の `recognize`）が、押下中でも押下を受け取っていないまま押され続けているキーでもない通常キーの離すを、修飾キーが押されているときに限り、その時点で押して離した組み合わせ（`KeyAction::Tap`）にする（[key-display.md](../requirements/key-display.md) の KEY-R-23）。表示は離した瞬間になり、そのキーには長押しの秒数を出さない。

## Context
- JocKey はどのアプリが前面にあっても、キーとマウスの押下・離し・ホイールを受け取る必要がある（F1・F2）。
- 要件からの制約：
  - NFR-1・KEY-R-16・MOU-R-7・MOU-INV-4：入力を観察するだけで、システム全体の入力を止めない・変えない・遅らせない。
  - NFR-2：exe 1 つ（フック用 DLL を同梱しない）。NFR-4・APP-R-17：フォルダの外へ書かない（`LowLevelHooksTimeout` などレジストリの調整は不可）。
  - NFR-5：Windows 10 1703 以降と Windows 11（x64）。
  - OV-R-5・KEY-R-11：長押しの秒数は押した時刻から数え、オートリピートは使わない → 押した時刻とリピートの識別が要る。
  - OV-R-7・KEY-R-18・MOU-R-13：押下を受け取っていないキー・ボタンは離すまで使わない → 起動時・表示停止の解除時に押下中のものを知る必要がある。
  - KEY-R-2・KEY-R-4・KEY-INV-16・Q-KEY-12（決定）：文字キーは押した瞬間の配列・Shift・Caps Lock で実際に入力される文字（Shift なしの英字は小文字）。
  - MOU-R-1・MOU-R-3・MOU-R-11・MOU-R-16：5 ボタン・ホイール上下左右、ダブルクリックは Windows と同じ判定。MOU-R-9・MOU-INV-7：カーソル移動は使わない。
  - OV-R-10：管理者として動くアプリが前面のときは表示されないことを制約として受け入れ、JocKey は自分から管理者の権限を求めない。
  - OV-R-11：プログラムが送った入力も表示し、キー割り当てツール使用時は割り当て後のキーを出す。
  - OV-R-12：マウスの左右を入れ替えていても、主ボタンを「左クリック」、副ボタンを「右クリック」と出す。
- 全体の入力を受ける手段は、低レベルフック（WH_KEYBOARD_LL / WH_MOUSE_LL）と Raw Input の 2 つ。比べた主な事実（出典は末尾）：
  - LL フックはシステムが導入スレッドの応答を待つ同期呼び出しで、詰まるとシステムの入力が止まる。タイムアウトすると Windows 7 以降は黙って外され、アプリは知る手段がない。Microsoft は多くの場合 Raw Input を勧めている〔MS：LowLevelKeyboardProc〕。
  - Raw Input（RIDEV_INPUTSINK）は前面でなくても WM_INPUT が非同期にポストされる〔MS：RAWINPUTDEVICE〕。RAWKEYBOARD に時刻の欄はない〔MS：RAWKEYBOARD〕。
  - どちらもオートリピートを示すフラグを持たない〔MS〕。
  - ToUnicodeEx の wFlags bit 2（0x4）は「キーボードの状態を変えない」（Microsoft の文書では Windows 10 1607 以降。NFR-5 の下限 1703 はそれより後なので、対象のすべての OS で使える）。立てないと前面アプリのデッドキー等の入力を壊しうる〔MS：ToUnicodeEx〕。
  - uiAccess=true は Authenticode 署名と安全な場所へのインストールが必須〔MS：Security Considerations for Assistive Technologies〕。

## Decision
1. **受け取り**：キーボード（Usage Page 0x01 / Usage 0x06）とマウス（0x01 / 0x02）の両方を `RegisterRawInputDevices` に `RIDEV_INPUTSINK` で登録し、入力スレッドのメッセージ専用ウィンドウ（`HWND_MESSAGE`）で WM_INPUT を受ける。スレッドとキューは ADR-0006。
2. **入力スレッドでの変換**（`input` モジュール。OS の型はここに閉じる）：
   - マウスの移動だけの WM_INPUT はすぐ捨てる（MOU-INV-7）。
   - キー：`MakeCode`・`Flags`（BREAK / E0 / E1）・`VKey` から、左右と拡張キーを区別したキーの識別に直す（VK_SHIFT は MakeCode で左右に分ける等）。
   - マウス：`usButtonFlags` の BUTTON_1〜5 の DOWN/UP を 5 ボタンに、`RI_MOUSE_WHEEL` / `RI_MOUSE_HWHEEL` を上下左右のホイールにする。それ以外の通知は捨てる（MOU-R-3）。
   - 時刻と位置：WM_INPUT を取り出したときの `GetMessageTime` を時刻に、`GetMessagePos` を押した位置にする。時計の扱いは ADR-0006。
3. **OV-R-12（左右の入れ替え）**：Raw Input のボタンは物理ボタンで来る見込み〔未確認 → E-IN-4〕なので、BUTTON_1/2 を受けるたびに `GetSystemMetrics(SM_SWAPBUTTON)` を読み、0 以外なら入れ替えて「主ボタン＝左」「副ボタン＝右」にしてから Domain へ渡す。
4. **OV-R-11（プログラムが送った入力）**：注入された入力を除かない。`RAWINPUTHEADER.hDevice` が NULL かどうか（注入の目印とされる。〔未確認〕）で振り分けない。キー割り当てツールの使用時に割り当て後のキーだけが見えるかは E-IN-5 で確かめる。
5. **OV-R-10（管理者として動くアプリ）**：回避策を入れない。uiAccess は署名とインストールが要り NFR-2・NFR-4 と両立しないので採らない。マニフェストは `asInvoker` とし、自分から昇格しない（ADR-0007）。
6. **オートリピート**：Raw Input にフラグがないので、押下中の集合を持ち、集合にあるキーの押下は「リピート」として新しい押下にしない。集合は Domain（F1 の `HeldKeys`、F2 の `ButtonState`）が持つ。入力スレッドはリピートも含めてそのまま渡す。
7. **起動時・表示停止の解除時の押下**：`GetAsyncKeyState` で全 VK とマウスボタンを読み、押下中のものの一覧（`PressedKeys`・`PressedButtons`。`Event::Pressed { keys, buttons }` で渡す）を作る。Domain はそれを「押下を受け取っていない」ものとして扱う（OV-R-7）。一覧は入力スレッドで作り、同じキューに積む（WM_INPUT との順序を保つため。ADR-0006）。左右の入れ替えは 3 と同じく SM_SWAPBUTTON で読み替える。
8. **文字（KEY-R-2・KEY-R-4・KEY-INV-16）**：入力スレッドで、キーを押した WM_INPUT を受けた時点で求め、`KeyEvent.ch` に入れる。
   - 配列：`GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow()))`（前面スレッドの配列）。
   - キーの状態配列は `GetKeyboardState` を使わず自前で作る：Shift（入力スレッドが受けた左右 Shift の押下・離しから）と Caps Lock のトグル（`GetKeyState(VK_CAPITAL) & 1`。新しさは E-IN-3）だけを立てる。Ctrl・Alt・Win は立てない（それらを伴うときは Domain がキー名で出し、`ch` を使わない。KEY-R-4）。
   - `ToUnicodeEx(..., wFlags = 0x4)`。戻り値が負（デッドキー）や 0 のときの表示は Q-KEY-11 の決定に従う（暫定はキー名）。
   - 入力スレッドで求める理由：KEY-INV-16 は「押した瞬間」の配列と状態を求めるが、メインスレッドは描画や設定ウィンドウで遅れうる。ToUnicodeEx（0x4）は状態を変えないので、入力スレッドで呼んでも前面アプリに影響しない。
9. **ダブルクリック（MOU-R-16）**：Windows の通知を使わず Domain（F2）で自前判定する。判定の値は `GetDoubleClickTime` と `SM_CXDOUBLECLK` / `SM_CYDOUBLECLK` を Shell（`system`）が読み、WM_SETTINGCHANGE で読み直して Domain に渡す。位置は 2 の `GetMessagePos`（物理ピクセル。ADR-0007 の PerMonitorV2 による）。
10. **ホイールの目盛り（MOU-R-11）**：`usButtonData`（符号付き）を方向ごとに積算し、WHEEL_DELTA（120）に達するごとに 1 目盛りとして 1 件の入力にする（高分解能ホイールの小さな値で目盛り数が増えないようにするため）。方向が変わったら積算を捨てる。
11. **差し替えの境界**：入力スレッドの出力を Application の `Event`（`Key(KeyEvent)`・`Mouse(MouseInput)`・`Pressed { keys, buttons }`）とその時刻 `Millis` に固定する。取得方式の trait は作らない（実装は 1 つ。ARC-SOLID）。代替に切り替えるときは `input` モジュールの内側だけを書き換える。

### 代替（キーだけ WH_KEYBOARD_LL）に切り替える条件
次のどれかが成り立ったら、キーだけを WH_KEYBOARD_LL（exe のモジュールハンドルで導入、DLL なし）にする。マウスは Raw Input のままにする（WH_MOUSE_LL は移動ごとに同期で呼ばれ NFR-1 に最も不利なため）。
- E-IN-1 が不合格：メッセージ専用ウィンドウでも、表示しない最上位ウィンドウ（WS_EX_TOOLWINDOW）でも、他アプリが前面のときにキーの WM_INPUT が届かない。
- E-IN-2 が不合格：WM_INPUT の `GetMessageTime` が押した時刻ではなく取り出した時刻で、メインスレッドや入力スレッドの遅れに引きずられ、0.1 秒刻みの秒数や 500 ms のダブルクリック判定がずれる。
- E-IN-3 が不合格：Raw Input の VKey・MakeCode からでは、JIS・US 配列で KEY-INV-16 の文字を正しく求められず、LL フックの vkCode では求められる。
- E-IN-5 が不合格：キー割り当てツールの使用時に、Raw Input では割り当て前の物理キー（または両方）が見え、LL フックでは割り当て後のキーだけを受けられる（OV-R-11）。両方とも割り当て前を見る場合は切り替えず、OV-R-11 との差を未解決として要件に返す。

切り替えた場合も、コールバック内では構造体をコピーしてキューに積み、すぐ `CallNextHookEx` を返す（KEY-R-16）。黙って外れることへの見張り（`GetLastInputInfo` との比較など）を同時に設計する（E-IN-6 の材料）。

## Consequences
- 良い：
  - 他アプリの入力を待たせない（NFR-1、KEY-R-16、MOU-R-7）。LL フックのように黙って外れることがない。
  - DLL・レジストリ・ファイルが要らない（NFR-2、NFR-4）。`SetWindowsHookExW` を import しない。
  - キーとマウスが同じ仕組み・同じスレッドで届き、順序が保たれる。
  - OV-R-11・OV-R-12 は Shell の 2 か所（注入を除かない・SM_SWAPBUTTON の読み替え）で満たし、Domain は「主・副」と「入力された文字」だけを知る。
- 悪い・制約：
  - 押した時刻と位置は `GetMessageTime` / `GetMessagePos` で代用する（精度は E-IN-2・E-IN-4）。
  - 左右・E0/E1・テンキーの「偽 Shift」・Pause の E1 列などの変換表を自前で持つ（純粋関数にして単体テストする）。
  - 注入かどうかを公式に見分ける手段がない（OV-R-11 では見分ける必要がない）。
  - ToUnicodeEx の 0x4 は Windows 10 1607 より前では使えないが、NFR-5 の下限（1703）はそれより後なので、対象の OS では制約にならない。
  - 管理者として動くアプリが前面の間と、安全なデスクトップ（UAC・Ctrl+Alt+Del）の間は入力が届かない見込み（OV-R-10。〔未確認 → E-IN-6〕）。その間に離したキーが「押したまま」に残りうる（Q-KEY-8、Q-MOU-10。未解決 1）。
  - 入力スレッドは、文字を求めるためだけに Shift の押下と Caps Lock を自分でも読む（Domain の修飾キーの追跡とは別。押した瞬間の値が要るため）。
  - Windows が先に取るキー（Alt・Win を押したままの `Tab`）は押すが届かない（E-IN-8）。離すから組み合わせを補う（KEY-R-23）が、表示は離した瞬間になり、秒数は出せない。

## Alternatives
| 案 | 判断 | 理由 |
|---|---|---|
| (a) WH_KEYBOARD_LL + WH_MOUSE_LL | 不採用 | 同期呼び出しで、JocKey が詰まるとシステムの入力が止まる（特にマウス移動ごと）。タイムアウトで黙って外れる（NFR-1、配信中に気付けない） |
| (c1) キー = WH_KEYBOARD_LL、マウス = Raw Input | 予備 | 上の「切り替える条件」のときに採る。キーの同期呼び出しのリスクは残る |
| (c2) キー = Raw Input、マウス = WH_MOUSE_LL | 不採用 | 移動ごとの同期フックを残し、NFR-1 に最も不利 |
| uiAccess=true で昇格アプリ上の入力も受ける | 不採用 | 署名と安全な場所へのインストールが必須で、NFR-2・NFR-4 と両立しない。OV-R-10 で制約として受け入れた |
| WH_KEYBOARD / WH_GETMESSAGE などの通常のグローバルフック | 不採用 | DLL を他プロセスへ注入する必要があり NFR-2 に反する〔MS：SetWindowsHookExW〕 |
| 文字をメインスレッドで求める | 不採用 | 押した瞬間の配列・状態（KEY-INV-16）からずれうる |
| リピート除去を入力スレッドで行う | 不採用 | OV-R-7 の「受け取っていない押下」の集合（Domain が `resync` で持つ）と同じ集合で判定する必要があり、Domain に置けば Linux でテストできる |

## 工程 3 で確かめる実験
各 10〜50 行程度の使い捨て exe。実機 Windows 10 / 11、JIS 配列 + Microsoft IME と US 配列。

| ID | 確かめること | 合格条件 | 落ちたら |
|---|---|---|---|
| E-IN-1 | RIDEV_INPUTSINK を HWND_MESSAGE のウィンドウに登録し、他アプリが前面のときにキー・マウスの WM_INPUT が届くか | 届く | 表示しない最上位ウィンドウ（WS_EX_TOOLWINDOW）に変える。それも駄目ならキーは代替 |
| E-IN-2 | WM_INPUT 中の `GetMessageTime` と、同時に入れた LL フックの `KBDLLHOOKSTRUCT.time` の差。入力スレッドを 200 ms 止めたときも差が小さいか | 差が数 ms 以内で、処理の遅れに引きずられない | キーは代替。マウスは ADR-0006 の時刻の決め方を見直す |
| E-IN-3 | JIS・US 配列 × Caps オン/オフ × Shift で、自前の状態配列＋前面スレッドの配列＋`ToUnicodeEx(0x4)` が「a / A / !」等を返すか（Shift なしの英字が小文字か）。US-International で前面アプリのデッドキー入力が壊れないか。`GetKeyState(VK_CAPITAL)` が最新か。コンソール／Windows Terminal が前面のときの配列 | すべて期待どおり、前面アプリの入力が壊れない | 状態配列の作り方を変える／Caps は自前のトグルにする。それでも駄目ならキーは代替 |
| E-IN-4 | `usButtonFlags` で X1/X2・水平ホイールが取れるか。`GetMessagePos` が押した時の位置か（動かしながらクリック）。SwapMouseButton 時に物理ボタンで届くか、SM_SWAPBUTTON の読み替えで主ボタンが「左」になるか。自前のダブルクリック判定が CS_DBLCLKS の検証用ウィンドウの WM_LBUTTONDBLCLK と一致するか（DPI 150% のモニタも。SM_CXDOUBLECLK を DPI に合わせる必要があるか） | すべて一致 | 位置が不正確ならマウスの位置の取り方を見直す（WH_MOUSE_LL は NFR-1 とのトレードオフを新しい ADR に記録してから） |
| E-IN-5 | 注入：SendInput・スクリーンキーボードの入力が Raw Input に届くか（hDevice が NULL か）。キー割り当てツール（LL フックで物理キーを握りつぶして別キーを送る類、例：PowerToys Keyboard Manager）の使用時に、Raw Input と LL フックそれぞれで割り当て前・後のどちらが見えるか | Raw Input で注入が届き、割り当て後のキーだけが見える | 上の「切り替える条件」に従う |
| E-IN-6 | 管理者として実行したメモ帳が前面のとき、非昇格の JocKey に Raw Input が届くか。JocKey を管理者として実行したら届くか。昇格ウィンドウ・安全なデスクトップで離したキーが `GetAsyncKeyState` で離しとして見えるか。（代替用）LL フックを exe のモジュールハンドルで DLL なしに導入でき、黙って外れたことを検知できるか | 結果を記録（OV-R-10 の案内と未解決 1 の材料） | — |
| E-IN-7 | マウスを高速に動かし続けたときの CPU 使用率と、他アプリのカーソルの遅れ | CPU がほぼ 0%、遅れなし | 移動の WM_INPUT の扱いを見直す |
| E-IN-8 | Raw Input と WH_KEYBOARD_LL で同時に記録し、Windows が先に取るキー（Alt + Tab・Win + Tab の `Tab`）の押す・離すがそれぞれに届くか | 結果を記録（2026-12-26 の改訂） | 押すが届かなければ、Raw Input のまま離すで補う（KEY-R-23） |

## 未解決
1. 離す通知を取りこぼしたとき（昇格ウィンドウ・安全なデスクトップ・ロック画面）の戻し方は要件の Q-KEY-8・Q-MOU-10 で未決。候補：押下中の集合が空でない間だけ低頻度で `GetAsyncKeyState` と突き合わせる、セッションのロック通知で全押下を捨てる。E-IN-6 の結果を添えて要件側で決める。
2. 管理者として動くアプリが前面のときに届かないことの公式の根拠は見つかっていない〔未確認〕（E-IN-6）。
3. 注入の目印（hDevice が NULL）は通説で公式の記述はない〔未確認〕。本 ADR は目印を使わないので、確認は E-IN-5 の記録だけ。
4. IME が有効な配列で ToUnicodeEx が下位の物理配列の文字を返すか〔未確認〕（KEY-R-4「IME の変換は反映しない」に合う見込み。E-IN-3）。
5. AltGr で入る文字を「Ctrl + Alt + E」とするか文字とするか（KEY-R-4 の解釈。日本語配列が主なら後回し可）。
6. JIS 配列の Caps Lock（Shift + 英数）と IME オン時のトグルの読み方（E-IN-3）。
7. セキュリティソフトの誤検知の程度〔未確認〕。

## 出典
Microsoft Learn（2026-12-25 確認。ToUnicodeEx と RAWMOUSE は 2026-12-26 に確認し直した）。括弧の中は本 ADR が根拠にした記述の要点。
- LowLevelKeyboardProc：https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc （導入スレッドへの同期の呼び出しで、導入スレッドにメッセージループが要る。`LowLevelHooksTimeout` を過ぎると次のフックへ渡され、Windows 7 以降は黙って外される。1709 以降はタイムアウトの上限が 1000 ms。多くの場合 Raw Input を勧める）
- KBDLLHOOKSTRUCT：https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct （`time` は `GetMessageTime` と同じ時刻。注入の印 `LLKHF_INJECTED`。リピートの印はない）
- MSLLHOOKSTRUCT：https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct （`time`・`mouseData`・`LLMHF_*`）
- SetWindowsHookExW：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexw （LL フックはグローバルだけ。WH_KEYBOARD などのグローバルフックは DLL を他のプロセスに読み込ませる）
- ToUnicodeEx：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-tounicodeex （wFlags の bit 2 は「keyboard state is not changed (Windows 10, version 1607 and newer)」。状態配列の Caps Lock はトグルのビットだけを見る。デッドキーで負を返す。bit 2 を立てないとカーネルのキーボードの状態を変えうる）
- GetKeyboardLayout：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getkeyboardlayout （スレッドごとの配列）
- RAWINPUTDEVICE：https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice （`RIDEV_INPUTSINK` は前面でなくても受け取り、`hwndTarget` が要る）
- RAWKEYBOARD：https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawkeyboard （`MakeCode`・`Flags`・`VKey`。時刻の欄もリピートの印もない）
- RAWMOUSE：https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawmouse （`usButtonFlags` は `RI_MOUSE_BUTTON_1`〜`5` の DOWN / UP と `RI_MOUSE_WHEEL`・`RI_MOUSE_HWHEEL`。ホイールのとき `usButtonData` は符号付きの回転量で、WHEEL_DELTA（120）に達するまで足し合わせてよい）
- Mouse Input Overview：https://learn.microsoft.com/en-us/windows/win32/inputdev/about-mouse-input （ダブルクリックの判定は時間と矩形）
- Security Considerations for Assistive Technologies：https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview （uiAccess=true は署名と安全な場所へのインストールが要る）

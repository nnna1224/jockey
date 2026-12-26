# ADR-0009 二重起動を名前付きミューテックスで判定し、メッセージ専用ウィンドウへ知らせる

## Status
Accepted（2026-12-25）

2026-12-26 改訂：
- NFR-4 の対象を「JocKey が自分で書くもの」に限り、Windows 自身が残す記録は対象外とした（Q-APP-11 で決定）のに合わせ、Context に書き足した。あわせて、知らせにトースト通知・トレイのバルーン通知を使わないことを Decision に足した。
- 1 つ目が知らせを受けた後の扱いを、反復ごとの暫定として書き足した（「1 つ目での扱い」）。
- 反復 4 の後半で設定ウィンドウを作り、「1 つ目での扱い」を目標の形（設定ウィンドウを開く・前面に出す）にした。暫定のメッセージボックス（`already_running`）は消した。

## Context
- すでに JocKey が常駐しているときに起動されたら、新しい方は常駐せずにすぐ終わり、常駐中の JocKey が設定ウィンドウを開く（開いていれば前面に出す）。常駐中の表示状態と終了の確認の有無は変えない（APP-R-4、Q-APP-2）。
- 同じ利用者のデスクトップで常駐する JocKey は最大 1 つ（APP-INV-1）。設定ウィンドウは同時に最大 1 つ（APP-INV-5）。
- 二重起動のときは終了の確認を出さない（APP-R-16）。
- 判定のために exe のフォルダの外に永続的な痕跡を残さない。強制終了した後も残らない。実行中だけ存在し、終われば OS が片付けるもの（OS のオブジェクトなど）は痕跡に当たらない（APP-R-17、APP-INV-16、NFR-4）。Windows 自身が残す記録（トレイアイコンの表示の設定、実行の履歴など）は対象外だが、使わなければ記録を残させずに済む機能（トースト通知・トレイのバルーン通知など）は使わない（Q-APP-11 で決定）。
- JocKey を管理者として実行する場合がある（OV-R-10）。

## Decision
### 判定
- 起動の最初に、名前付きミューテックス `Local\JocKey-{GUID}` を `CreateMutexW` で作る。GUID は JocKey に固有の固定値で、工程 3 で生成して定数にする。
- `GetLastError` が `ERROR_ALREADY_EXISTS`、または `CreateMutexW` が失敗して `GetLastError` が `ERROR_ACCESS_DENIED` を返したら、二重起動とみなす。後者は、管理者として動いている JocKey のミューテックスを普通の権限で開けない場合を見込んだもの：名前がすでにあると `CreateMutexW` は `MUTEX_ALL_ACCESS` を求め、既定のセキュリティ記述子の ACL は作った側のトークンから来る〔MS：CreateMutexW〕。ただし、そのとき返るエラーが `ERROR_ACCESS_DENIED` であることは公式の文書に書かれていない〔未確認 → E-SI-2〕。
- 1 つ目はミューテックスのハンドルをプロセスが終わるまで持つ。明示して解放しない。プロセスが終われば（強制終了を含む）OS がハンドルを閉じ、ミューテックスは消える。

### 既存の JocKey への知らせ
- 1 つ目は、メインスレッドに JocKey 固有のクラス名でメッセージ専用ウィンドウ（親が `HWND_MESSAGE`）を持つ。このウィンドウは入力スレッドからの起床の通知なども受ける（ADR-0006）。管理者として動いているときも普通の権限の 2 つ目から届くよう、知らせのメッセージ（`WM_APP` の範囲の固定値）だけを `ChangeWindowMessageFilterEx(MSGFLT_ALLOW)` で受け入れる（そのウィンドウだけ、低い権限のプロセスからのそのメッセージを通す〔MS：ChangeWindowMessageFilterEx〕）。
- 2 つ目は `FindWindowExW(HWND_MESSAGE, None, クラス名, None)` で 1 つ目のウィンドウを探し、`GetWindowThreadProcessId` で得た 1 つ目のプロセスに `AllowSetForegroundWindow` で前面に出る権利を渡してから、`PostMessageW` で知らせを送り、終了の確認を出さずにすぐ終わる。
- ミューテックスはあるのにウィンドウがまだない（1 つ目が起動の途中）ときは、2 つ目は短い間（例：50 ms おきに 1 秒まで）探し直し、見つからなければ何もせずに終わる。

### 1 つ目での扱い
- 1 つ目が設定ウィンドウを開く・前面に出す（APP-R-4、APP-R-9）。表示状態と終了の確認には触れない。知らせは `Event::Ui(UiCommand::OpenSettings)` にして `Engine` に渡す（トレイの「設定」と同じ入口。設定ウィンドウの開閉の状態は `Engine` が持つ）。2 つ目から受けた前面に出る権利で、設定ウィンドウを `SetForegroundWindow` で前面に出す。
- 経緯：反復 3 までは設定ウィンドウがなかったので、`already_running` が「すでに起動しています」をメッセージボックスで知らせていた（当初はトレイのバルーン通知だったが、Q-APP-11 の決定に合わせてメッセージボックスに替えた。519b34c）。反復 4 の後半で設定ウィンドウを作り、`already_running` を消した。
- 知らせに、トースト通知・トレイのバルーン通知（`Shell_NotifyIconW` の `NIF_INFO`）は使わない（APP-R-17）。Windows 10 以降ではバルーンも通知センターの通知として扱われ、通知の設定・履歴として Windows に記録が残りうる〔未確認。使わないので確かめない〕。

### 置く場所
- Shell の `instance` モジュール：`acquire() -> Result<Acquired>`（`First(InstanceGuard)` ｜ `AlreadyRunning`）、`notify_running()`、1 つ目のメインのウィンドウで知らせを受け入れる `listen(main)`（`ChangeWindowMessageFilterEx`）と、そのウィンドウのクラス名 `MAIN_CLASS`・知らせのメッセージ `WM_APP_SECOND_INSTANCE`。メインのウィンドウを作り、知らせを受けて扱うのは `event_loop`。

## Consequences
- 良い：ミューテックスもウィンドウも実行中だけのカーネル・ウィンドウのオブジェクトで、ファイル・レジストリに何も書かない。強制終了の後も残らず、次の起動を誤って二重起動とみなさない（APP-R-17）。
- 良い：`Local\` はセッションごとの名前空間で、ユーザーの簡易切り替えはセッションで実現され、ログオンした利用者ごとに別のセッションになる〔MS：Kernel object namespaces〕。したがって「同じ利用者のデスクトップで 1 つ」（APP-INV-1）に合う。別の利用者のセッション（ユーザーの切り替え、リモートデスクトップ）の JocKey とは干渉しない。
- 良い：メッセージ専用ウィンドウは画面に出ず、列挙されず、ブロードキャストを受けない。`FindWindowExW` の親に `HWND_MESSAGE` を渡すとメッセージ専用ウィンドウを探す〔MS：Window Features、FindWindowExW〕。ミューテックスがセッションごとなので、探すのは同じセッションに 1 つ目がいるときだけになる。探す範囲が呼んだスレッドのデスクトップに限られるかは公式の文書に書かれていない〔未確認 → E-SI-1〕。
- 良い：`AllowSetForegroundWindow` により、利用者が起動した 2 つ目の前面に出る権利を 1 つ目に渡せる（呼ぶ側が前面に出せる状態であることが条件。〔MS：AllowSetForegroundWindow〕）ので、開いた設定ウィンドウが他のウィンドウの後ろに隠れにくい。
- 悪い：起動の途中で 2 つ目が来たときのため、探し直しの待ちがある。
- 悪い：管理者として動く 1 つ目と普通の権限の 2 つ目の組み合わせは、ミューテックスの権限と UIPI（メッセージの制限）に左右される。工程 3 で確かめる（E-SI-2）。
- メッセージ専用ウィンドウはブロードキャストを受けない。トレイの出し直し（APP-R-13）に要る `TaskbarCreated` はブロードキャストなので、トレイのウィンドウは別に持つ（`tray` モジュール。[構成](../architecture/overview.md)）。

## Alternatives
- ファイルロック（exe のフォルダのロックファイル）：フォルダの中なので NFR-4 には反しないが、強制終了で残ったファイルを次の起動で「動いている」と誤るか、消す処理が要る。書き込めないフォルダ（APR-R-22 の例）では作れない。
- ウィンドウ名・クラス名の検索だけ（`FindWindowW`）：2 つ同時に起動すると、どちらも相手のウィンドウを見つけられずに両方常駐しうる（判定と作成が原子的でない）。
- `Global\` のミューテックス：別の利用者のセッションの JocKey まで 1 つに数え、APP-INV-1（同じ利用者のデスクトップで 1 つ）に合わない。
- `RegisterWindowMessage` で登録したメッセージを `HWND_BROADCAST` で一斉送信する：登録したメッセージはセッションが終わるまで登録されたまま残り〔MS：RegisterWindowMessageW〕、`HWND_BROADCAST` へのポストはシステムのすべてのトップレベルウィンドウに届く〔MS：PostMessageW〕。知らせる相手は 1 つなので一斉送信は要らない。メッセージ専用ウィンドウはブロードキャストを受けない〔MS：Window Features〕ので、受け取るには別にトップレベルウィンドウも要る。

## 出典
Microsoft Learn（2026-12-26 確認）。括弧の中は本 ADR が根拠にした記述の要点。
- Kernel object namespaces：https://learn.microsoft.com/en-us/windows/win32/termserv/kernel-object-namespaces （セッションごとに名前空間があり、`Local\` は自分のセッションの名前空間に作る。ユーザーの簡易切り替えはセッションで実現され、ログオンした利用者ごとに別のセッションになる。全セッションで 1 つにするなら `Global\` を使う）
- CreateMutexW：https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createmutexw （名前がすでにあれば既存のハンドルを返して `ERROR_ALREADY_EXISTS`。その場合は `MUTEX_ALL_ACCESS` を求める。既定のセキュリティ記述子の ACL は作った側のトークンから来る。プロセスが終わればハンドルは閉じられ、最後のハンドルが閉じるとミューテックスは消える。権限が足りないときのエラーの値は書かれていない）
- Window Features（Message-Only Windows）：https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features （メッセージ専用ウィンドウは表示されず、列挙されず、ブロードキャストを受けない。探すときは `FindWindowEx` の親に `HWND_MESSAGE` を渡す）
- FindWindowExW：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-findwindowexw （親が `HWND_MESSAGE` ならすべてのメッセージ専用ウィンドウを探す）
- ChangeWindowMessageFilterEx：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-changewindowmessagefilterex （`MSGFLT_ALLOW` で、低い権限のプロセスからのそのメッセージをそのウィンドウに通す）
- AllowSetForegroundWindow：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-allowsetforegroundwindow （前面に出せるプロセスが、指定したプロセスに前面に出す権利を与える。呼ぶ側が前面に出せないと失敗する）
- RegisterWindowMessageW：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerwindowmessagew （協調する 2 つのアプリの通信のために使う。同じ文字列を登録すれば同じ値が返る。メッセージはセッションが終わるまで登録されたまま残る）
- PostMessageW：https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew （`HWND_BROADCAST` なら、システムのすべてのトップレベルウィンドウ（無効・非表示の所有されないウィンドウを含む）にポストされ、子ウィンドウにはポストされない。`HWND_BROADCAST` で通信するアプリは `RegisterWindowMessage` で固有のメッセージを得る）

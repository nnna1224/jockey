# JocKey の品質特性のシナリオ（TST-QAS）

品質の要求 NFR-1〜NFR-5（[要件の全体像](requirements/overview.md#品質の要求)）を、刺激・環境・応答・測定のシナリオにし、測定方法と目標値と結果を書く。要求の文は全体像が正で、ここでは書き直さない。工程 3 の実験（[構成の 12 節](architecture/overview.md#12-工程-3-で確かめる実験)）の結果は 12 節が正で、ここでは ID で参照する。

- 測定の種類：**自動**は [`tools/check-nfr.sh`](../tools/check-nfr.sh)（ソースと release の exe の検査。`nix develop -c tools/check-nfr.sh`）、**実機・入力なし**は [`tools/measure-idle.ps1`](../tools/measure-idle.ps1)（release の exe を一時フォルダに複製して起動し、放置して測り、止めて消す。使い方は先頭のコメント）、**実機・入力あり**は利用者が行う手順（[手順](#利用者が行う測定の手順)）。ビルドのたびの静的な検査（clippy の禁止、`no_std`）は [構成の 10 節](architecture/overview.md#10-境界を静的に守る方法) が正。
- 目標値の「暫定」は、要件や実験から導けず仮に置いた値で、[疑問](#疑問) で決める。決めたものは目標値に「（Q-… で決定）」と書く。
- 結果の日付はすべて 2026-12-26。実機は開発者の Windows 11 の PC（表示の拡大は DPI 144）。

## シナリオ

| ID | 刺激 | 環境 | 応答 | 測定 | 目標値 | 結果 |
|---|---|---|---|---|---|---|
| QAS-1-1（NFR-1） | 利用者がメモ帳を前面にして文字キーを押す | release、既定の設定、60 Hz のモニタ、普段の負荷 | オーバーレイに項目が出る | 実機・入力あり（手順 M-1）：OBS で画面を 60 fps で録画し、メモ帳に文字が出たフレームからオーバーレイに項目が出たフレームまでのフレーム数を 10 回数える | 暫定：中央値 2 フレーム（33 ms）以内、最大 3 フレーム（50 ms）以内（Q-QAS-1） | 利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |
| QAS-1-2（NFR-1） | 利用者が文字を打ち、マウスを動かす | JocKey のメインスレッドが詰まっている（終了の確認・メッセージボックスを出している、フェード中） | 前面のアプリに入力が遅れずに届き、カーソルが遅れない | 自動：exe が `SetWindowsHookEx` を取り込まない（入力は非同期の Raw Input だけ。ADR-0004）。実機・入力あり（手順 M-2）：終了の確認を出したままメモ帳に打つ | フックを取り込まない。打った文字・カーソルの遅れを感じない | 自動は合格。実機は利用者が確かめ、問題なし（2026-12-26。E-IN-7、E-MD-2 と同じ操作） |
| QAS-2-1（NFR-2） | 何もしない（60 秒） | release、起動して 5 秒後から、設定ファイルなし、利用者の入力なし（`GetLastInputInfo` が測定中に変わらない） | スレッドが起きず、CPU を使わない | 実機・入力なし：`measure-idle.ps1` の `IdleCpuMs`（CPU 時間の差）と `IdleContextSwitches`（前後の両方にいたスレッドのコンテキストスイッチの差の和） | 0 ms・0 回（ADR-0005 の「何もないときは起きない」、ADR-0006） | 合格：0 ms・0 回（60 秒×2 回）。E-RD-4・E-TH-4 も参照 |
| QAS-2-2（NFR-2） | 起動して放置する／表示する | release | メモリが小さい | 実機・入力なし：`measure-idle.ps1` の `WorkingSetMB`・`PrivateMB`。表示中は E-RD-4 と手順 M-3 | 作業セット 32 MB 以下（表示中も。Q-QAS-3 で決定）、プライベート 16 MB 以下（暫定の目安） | 放置：作業セット 16.2 MB、ピーク 16.3 MB、プライベート 3.2 MB、スレッド 4、ハンドル 200。表示中：約 23 MB（E-RD-4）。動作中（手順 M-3）：利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |
| QAS-2-3（NFR-2） | release をビルドする | `cargo build --release`（LTO・codegen-units 1） | exe が小さい | 自動：exe のバイト数 | 1,048,576 バイト（1 MiB）以下（Q-QAS-2 で決定） | 合格：603,648 バイト（v1.0.0。記号表を除き（strip）、ビルドした場所のパスを消した後。その前は 773,012、版の情報を埋め込む前は 772,497。E-RD-1 の反復 1 は 535,167、反復 2 は 588,458） |
| QAS-2-4（NFR-2） | exe 1 つだけを別の PC に置いて起動する | ランタイム・DLL を入れていない Windows | 起動する | 自動：bin ターゲットが `jockey` の 1 つだけ、実行時の依存クレートが workspace と `windows` 系だけ、取り込む DLL が Windows 標準のものだけ（ADR-0002、ADR-0005） | すべて満たす | 合格。取り込む DLL：`api-ms-win-core-synch-l1-2-0`・`api-ms-win-core-winrt-error-l1-1-0`・`api-ms-win-shcore-scaling-l1-1-1`・`comctl32`・`d2d1`・`dwrite`・`gdi32`・`kernel32`・`msvcrt`・`ntdll`・`oleaut32`・`shell32`・`user32`（ADR-0002 の当時あった `ws2_32` はいまは取り込まない） |
| QAS-2-5（NFR-2） | キーを 10 秒押し続ける／項目がフェードする／マウスを 10 秒動かし続ける | release、既定の設定 | CPU をほとんど使わない | 実機・入力あり（手順 M-3）：10 秒間の CPU 時間の差 | 1 コアあたり 1% 未満＝10 秒で 100 ms 未満（ADR-0005 の E-RD-4 の目安「1% 未満」を 1 コアあたりと読む。Q-QAS-4 で決定） | フェードは合格（E-RD-4。3 秒間で 0）。長押し・マウスの移動は利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |
| QAS-3-1（NFR-3） | 入力内容をファイル・ネットワークに出すコードを書こうとする | ソース・依存・exe | ビルドか検査が落ちる | 自動：clippy の `disallowed-*`（`std::fs`・`std::net`）、domain・app の `no_std`（構成 10 節）。`check-nfr.sh`：exe にビルドした人のホーム・リポジトリの絶対パスがない（flake の `--remap-path-prefix` と `strip`）、`windows` の features にネットワーク・レジストリ・通知がない、ソースに `std::net`・`std::process`・ネットワーク・レジストリ・特別なフォルダ・一時フォルダ・フック・トースト・`NIF_INFO` がない、ファイルの API を使うのは `settings_file.rs` だけ、exe がネットワークの関数を取り込まない | すべて満たす | 合格 |
| QAS-3-2（NFR-3） | 起動して放置する／利用者が打ち、設定を変える | release | ネットワークに出ない | 実機・入力なし：`measure-idle.ps1` の `TcpConnections`・`UdpEndpoints`。実機・入力あり（手順 M-4）：Process Monitor の TCP・UDP の操作 | 0 件 | 放置は合格（0・0）。入力ありは利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |
| QAS-3-3（NFR-3） | 利用者が文字やパスワードを打ち、設定を変える | release | ファイルに入力内容が書かれない | 実機・入力あり（手順 M-4）：Process Monitor で jockey.exe の書き込みを見て、書いた `jockey.ini` に打った文字がないことを確かめる | 書き込みは設定を変えたときの `jockey.ini.tmp`・`jockey.ini` だけで、中身は設定の項目だけ | 利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |
| QAS-4-1（NFR-4） | フォルダの外に書くコードを書こうとする | ソース・exe | 検査が落ちる | 自動：`check-nfr.sh`（レジストリ・特別なフォルダ・一時フォルダの API をソースにも exe の取り込みにも持たない、ファイルの API は `settings_file.rs` だけ、`settings_file.rs` が書くのは `beside_exe(NAME)`・`beside_exe(TEMPORARY)` だけ） | すべて満たす | 合格 |
| QAS-4-2（NFR-4） | 起動して放置し、強制終了する | release を空の一時フォルダに置く、設定ファイルなし | 何も書かない（APR-R-22。ファイルも作らない） | 実機・入力なし：`measure-idle.ps1` の `FilesInExeFolder`（exe のフォルダの中身）と `NewTracesOutsideFolder`（`%APPDATA%`・`%LOCALAPPDATA%`・`%TEMP%`・スタートアップ・ユーザーのフォルダの直下の名前に jockey を含むもの、`HKCU\Software` の jockey を含むキー、`Run` の値の前後の差） | フォルダは `jockey.exe` だけ、差は空 | 合格（名前で探す範囲だけ。すべての書き込みは QAS-4-3） |
| QAS-4-3（NFR-4） | 利用者が起動・入力・設定の変更・終了の確認・終了まで一通り使う | release | exe のフォルダの外に書かない | 実機・入力あり（手順 M-5）：Process Monitor で jockey.exe のファイル・レジストリの書き込みをすべて記録する | JocKey のコードによる書き込みは exe のフォルダの `jockey.ini.tmp`・`jockey.ini` だけ。OS の部品（IME・コモンコントロールなど）が jockey.exe の中で書くものは Q-APP-11 の対象外として記録する | 利用者が実機で確かめ、問題なし（2026-12-26。記録の内訳は残していない。書き込みできないフォルダでの保存は E-ST-1） |
| QAS-5-1（NFR-5） | release をビルドする | — | 対応する OS で動く形の exe になる | 自動：exe が x64（PE32+）で、マニフェスト（`PerMonitorV2`・`asInvoker`・`amd64`）が入っている（ADR-0007） | すべて満たす | 合格 |
| QAS-5-2（NFR-5） | exe を起動する | Windows 11 | 起動して常駐する | 実機・入力なし：`measure-idle.ps1` が起動から 65 秒動き続けること。表示は E-DPI-1・E-IN-1 | 起動して終わらない | 合格 |
| QAS-5-3（NFR-5） | exe を起動して使う | Windows 10 1703（下限）と Windows 10 22H2（x64。仮想マシンでよい） | 起動し、キーを表示し、設定ウィンドウが DPI に合って開く | 実機・入力あり（手順 M-6） | 「エントリポイントが見つからない」などで落ちず、すべて動く | 利用者が実機で確かめ、問題なし（2026-12-26。数値の記録なし） |

## 利用者が行う測定の手順

測定に入力が要るので、利用者が行う。PowerShell は `pwsh`（7）で行う。release の exe は `nix develop -c cargo build --release` で作った `target/x86_64-pc-windows-gnu/release/jockey.exe` を、Windows の空のフォルダ（例：`C:\jockey-test`）に複製して使う。終わったらフォルダごと消す。

- **M-1 表示の遅れ（QAS-1-1）**：メモ帳を前面にし、JocKey の表示の隅がメモ帳と同じモニタに映るようにする。OBS で画面全体を 60 fps で録画しながら、間を 1 秒ほど空けて文字キーを 10 回押す。録画をフレーム送りで見て、回ごとに「メモ帳に文字が出たフレーム」から「オーバーレイに項目が出たフレーム」までのフレーム数を書き留め、中央値と最大を求める。
- **M-2 入力を遅らせない（QAS-1-2）**：JocKey のトレイの「終了」で終了の確認を出したままにし、メモ帳で文字を打ち、マウスを大きく動かす。文字とカーソルが普段どおりに追従するかを見る。続けて、項目がフェードしている間にも同じことをする。
- **M-3 動作中の CPU・メモリ（QAS-2-2、QAS-2-5）**：JocKey を起動し、PowerShell で次を実行してから、10 秒の間に「キーを押し続ける」「マウスを動かし続ける」をそれぞれ別の回で行う。表示された `CpuMs` が 100 未満か、`WorkingSetMB`・`PrivateMB` が目標値以下かを見る。
  ```powershell
  $p = Get-Process jockey; $c = $p.TotalProcessorTime; Start-Sleep 10; $p.Refresh()
  [pscustomobject]@{ CpuMs = ($p.TotalProcessorTime - $c).TotalMilliseconds; WorkingSetMB = [math]::Round($p.WorkingSet64 / 1MB, 1); PrivateMB = [math]::Round($p.PrivateMemorySize64 / 1MB, 1) }
  ```
- **M-4 ネットワーク・ファイルに出さない（QAS-3-2、QAS-3-3）**：Process Monitor（Sysinternals）を起動し、フィルタを「Process Name is jockey.exe」にして記録を始める。JocKey を起動し、メモ帳で文と、試しのパスワードの文字列を打ち、マウスでクリックし、設定ウィンドウで文字サイズと隅を変える。記録を止め、Tools の Network Summary が空であること（TCP・UDP の操作が 0 件）と、Tools の File Summary で書き込みのあるファイルが exe のフォルダの `jockey.ini.tmp`・`jockey.ini` だけであることを見る。`jockey.ini` をメモ帳で開き、打った文やパスワードの文字列がないことを見る。
- **M-5 フォルダの外に書かない（QAS-4-3）**：M-4 の記録を、フィルタ「Process Name is jockey.exe」に加えて「Operation is WriteFile／SetRenameInformationFile／SetDispositionInformationFile／SetDispositionInformationEx／RegSetValue／RegCreateKey／RegDeleteValue／RegDeleteKey」で絞り込み、さらに CreateFile のうち Detail の Disposition が Create・OverwriteIf・Supersede のものも見る。起動から、入力、設定の変更、終了の確認の取り消し、もう一度の終了までを一通り行う。exe のフォルダの外への書き込みがあれば、その行の Stack（Event Properties の Stack タブ）を見て、jockey.exe のコードからか、OS の部品（`msctf.dll`・`comctl32.dll` など）からかを書き留める。
- **M-6 Windows 10 で動く（QAS-5-3）**：Windows 10 1703 と 22H2（x64）の仮想マシンに exe だけを置いて起動する。トレイにアイコンが出る、キーを押すと表示される、トレイから設定ウィンドウが開いて文字がぼやけない（表示の拡大を 150% にしても）、トレイから終了できる、を見る。起動時にエラーのメッセージボックスが出たら、その文面を書き留める。

## 疑問

- Q-QAS-1：表示の遅れ（QAS-1-1）の目標値を、メモ帳の表示との差（中央値 2 フレーム・最大 3 フレーム）にしてよいか。要件（NFR-1、MOU の品質の表）は「感じさせない」だけで数値がないので、前面のアプリ自身の表示を基準にした暫定。押した瞬間からの絶対の遅れ（例：100 ms 以内）を求めるなら、キーボードと画面を一緒に高速度撮影する測り方に変える。2026-12-26 に利用者が手順 M-1 を行い「問題なし」と報告したが、数値（中央値・最大のフレーム数）の記録がなく、この目標値と比べたとは読めないので、目標値は暫定のまま残す。
- Q-QAS-2（決定。2026-12-26。利用者の決定）：exe の大きさの上限は 1 MiB（1,048,576 バイト）とする。要件は「exe 1 つで動く」だけで大きさの数値がないので、当時の 772,497 バイトに余裕を持たせ、増えすぎに気付くための上限として置いた案を、利用者がそのまま採った。`tools/check-nfr.sh` が毎回確かめる。
- Q-QAS-3（決定。2026-12-26。利用者の決定）：メモリの上限は作業セット 32 MB とする（表示中も）。要件は「ほとんどない」だけなので、実測（放置 16.2 MB・表示中 約 23 MB、プライベート 3.2 MB）に余裕を持たせた案を、利用者が採った。プライベート 16 MB の上限は利用者の決定に含まれていないので、暫定の目安のまま残す。
- Q-QAS-4（決定。2026-12-26）：動作中の CPU の「1% 未満」（ADR-0005 の E-RD-4 の目安）は、1 コアあたり（10 秒で 100 ms 未満）と読む。タスクマネージャーの値（全コアの合計に対する割合）と読むと、論理プロセッサが複数ある PC では、その数の倍だけ緩くなる。手順 M-3 は `CpuMs` が 100 未満かを見る（1 コアあたりの読み）手順で、利用者がこれを行い「問題なし」と報告したので、厳しい方の読みで目標を満たした。緩い方に変える理由がないので、この読みで決定とする。

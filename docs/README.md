# JocKey の文書の索引

JocKey の文書を [Diátaxis](https://diataxis.fr/) の区分で並べる（DOC-DIA）。同じ情報は 1 か所だけに書き、ほかの文書からは参照する（DOC-SSOT）。文書を足したら、ここに載せる。

## How-to（使い方の手順）

| 文書 | 内容 |
|---|---|
| [README](../README.md) | ダウンロード・使い方・設定・アンインストール・ビルド・テスト・配る zip の作り方の手順 |

## Reference（仕様と記録）

| 文書 | 内容 |
|---|---|
| [要件の全体像](requirements/overview.md) | 目的、品質の要求（NFR-1〜NFR-5）、機能とリリースの区切り、機能横断の決めごと（OV-R-*） |
| [F1 キー入力の表示](requirements/key-display.md) | キー・ショートカット・修飾キー・長押し・同時押しの表示の規則（R1） |
| [F2 マウス操作の表示](requirements/mouse-display.md) | クリック・ダブルクリック・ホイールの表示の規則（R1） |
| [F3 アプリの操作と設定ウィンドウ](requirements/app-control.md) | 常駐・トレイのメニュー・一時停止・二重起動・終了の確認（R1） |
| [F4 見た目と位置の設定](requirements/appearance.md) | 表示先のモニタ・隅・文字サイズ（R1）と、R2 で足す見た目の設定、設定ファイルの読み書きの規則 |
| [F5 連続入力のまとめ](requirements/input-grouping.md) | 文字入力・連打のまとめ（R2。未実装） |
| [F6 機密入力の非表示](requirements/privacy.md) | パスワードなどを映さない仕組み（R3。未実装） |
| [要件とテストの対応表](requirements/traceability.md) | R1 の要件 ID ごとの、確かめるテストと実機での確認 |
| [品質特性のシナリオ](quality.md) | NFR ごとの刺激・環境・応答・測定、目標値と結果、利用者が行う測定の手順 |
| [構成](architecture/overview.md) | C4 の図、クレートとモジュール、公開 API、処理の流れ、スレッド、境界の守り方、実装の状況 |
| [第三者のソフトウェアの表示](../THIRD-PARTY-NOTICES.txt) | exe に静的に含まれる第三者のソフトウェアの著作権の表示とライセンスの原文、出典と版 |

## Explanation（設計の背景）

設計の判断の理由と、採らなかった案（DOC-ADR）は [`adr/`](adr/) に 1 判断 1 文書で書く。一覧と Status は [構成の 13 節](architecture/overview.md#13-adr-の一覧) が正で、ここには書き直さない。

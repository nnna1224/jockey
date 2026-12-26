# 要件とテストの対応（TST-RT）

R1 の要件 ID ごとに、確かめるテストと実機での確認をまとめる。要件の文は各仕様書が正で、ここには書き直さない。

- テスト名は要件 ID で始め、テストの前の注記に確かめる要件 ID を並べる（例：`// KEY-R-11, KEY-INV-15：…`）。下の表の「テスト」の列は、テスト名と注記に書いた ID から集めたもの。テストを足す・名前を変えるときは、注記の ID とこの表を一緒に直す。
- 置き場所：仕様書ごとに対応の表の形がそろっていない（key-display.md・mouse-display.md・overview.md には表がなく、appearance.md のシナリオの表はすでに 5 列ある）ので、各仕様書に列を足さず、この 1 ファイルに置く。
- テストの場所：`crates/jockey-app/tests/*.rs`（シナリオ）、`crates/jockey-domain/src/*.rs` の単体テスト、`crates/jockey-app/tests/properties.rs`（性質のテスト PBT-1〜PBT-12 と、反例から作った例。性質は、確かめる不変条件・ルールの行に並べる。不変条件ごとの扱いは「性質のテストの扱い」）。

## 確かめ方の区分

| 区分 | 意味 |
|---|---|
| 自動 | `cargo test-core` のテストで確かめる |
| 自動＋手動 | 中心部分（domain・app）は自動テストで、Shell（Win32）・画面の見た目・実機の操作は下の手動の確認で確かめる |
| 手動 | Shell の振る舞いだけで決まり、自動テストにできない。利用者が実機で確かめた（下の MC-1〜MC-11） |
| 手動（未確認） | 自動テストにできず、実機でもまだ確かめていない |
| QAS | 品質の要求（NFR）にかかわるもので、品質特性のシナリオ（TST-QAS。[quality.md](../quality.md)）で測る。表の行は、その要件を測るシナリオの対象であることを示す |

## 手動の確認（実機）

利用者が反復 1〜4 と R1 の仮の案の決定（2026-12-26）の後に、実機（Windows 11）で確かめたと報告した項目。実験の一覧と結果は [構成の 12 節](../architecture/overview.md#12-工程-3-で確かめる実験) が正。

| ID | 確かめたこと |
|---|---|
| MC-1 | Caps Lock のオン・オフと Shift で、入力される文字のとおりに表示される |
| MC-2 | オーバーレイの表示（隅の位置・縦の並び・フェードして消える・見た目） |
| MC-3 | 長押しの秒数（1.0 秒から数え上げ、離すと止まる） |
| MC-4 | 同時押しのまとめと、一部を離したときの残ったキーの項目 |
| MC-5 | Alt+Tab・Win+Tab の `Tab` を離した時点で表示する（E-IN-8） |
| MC-6 | マウスのボタン・ホイール・ダブルクリック |
| MC-7 | トレイの一時停止（アイコンの見た目・メニューのチェック）、トレイの右クリックのメニューとダブルクリック |
| MC-8 | 終了の確認（「終了」で終わる、「キャンセル」・閉じるで取り消す） |
| MC-9 | 二重起動で常駐中の JocKey の設定ウィンドウが開く |
| MC-10 | 設定ウィンドウで変えた値がすぐ効いて保存されること、文字サイズの確定、閉じるときの保存の失敗の知らせ |
| MC-11 | アイコン（exe とトレイ） |

## R1 の要件と確かめ方

196 件（OV-R 11、NFR 5、F1 43、F2 28、F3 32、F4 77）。自動 123、自動＋手動 34、手動 14、手動（未確認） 7、QAS 18。自動テストにできるのにテストがない要件はない。

### 機能横断（overview.md）

| ID | 確かめ方 | テスト | 手動・備考 |
|---|---|---|---|
| OV-R-1 | 自動 | `ov_r_1_transition_compares_stop_states` | — |
| OV-R-2 | 自動 | `app_r_6_pause_from_tray_enters_stop`<br>`apr_sc_41_stop_removes_held_and_fading_items`<br>`ov_r_2_snapshot_while_stopped_is_discarded`<br>`ov_r_7_input_lost_while_stopped_does_nothing`<br>`ov_r_2_clear_removes_everything`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| OV-R-3 | 自動 | `ov_r_4_fade_schedules_redraws_until_gone`<br>`ov_r_3_held_item_never_fades`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | — |
| OV-R-4 | 自動＋手動 | `ov_r_4_fade_schedules_redraws_until_gone`<br>`ov_r_4_fades_linearly_after_display_time_from_release`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | MC-2 |
| OV-R-5 | 自動＋手動 | `ov_r_5_hold_seconds_start_at_threshold_and_count_up_in_tenths`<br>`ov_r_5_hold_seconds_stop_at_release`<br>`ov_r_5_next_hold_change_is_threshold_then_each_tenth` | MC-3 |
| OV-R-6 | 自動 | `mou_r_12_only_combo_remains`<br>`mou_r_12_two_operations_leave_no_modifier_item` | — |
| OV-R-7 | 自動 | `key_r_18_auto_repeat_across_stop_is_not_shown`<br>`ov_r_7_launch_requests_pressed_snapshot`<br>`ov_r_7_keys_before_snapshot_are_discarded`<br>`ov_r_7_buttons_before_snapshot_are_discarded_but_wheel_passes`<br>`ov_r_7_snapshot_older_than_launch_is_ignored`<br>`ov_r_7_input_after_resume_before_snapshot_is_discarded`<br>`ov_r_7_input_lost_awaits_snapshot`<br>`ov_r_7_input_lost_while_stopped_does_nothing`<br>`ov_r_7_key_released_while_lost_is_released_at_snapshot`<br>`ov_r_7_key_still_held_stays_tracked`<br>`ov_r_7_key_pressed_while_lost_is_suppressed`<br>`ov_r_7_modifier_released_while_lost_is_released`<br>`ov_r_7_buttons_follow_snapshot` | — |
| OV-R-9 | 自動＋手動 | `key_r_20_items_are_listed_oldest_first` | 縦だけ（横は R2）。MC-2 |
| OV-R-10 | 手動（未確認） | — | E-IN-6 |
| OV-R-11 | 手動（未確認） | — | E-IN-5 は一部合格（プログラムが送った入力は表示される。キー割り当てツールは未確認） |
| OV-R-12 | 手動（未確認） | — | E-IN-4 |
| NFR-1 | QAS | — | QAS-1-1・QAS-1-2。入力を遅らせない。E-IN-2・E-IN-7 |
| NFR-2 | QAS | `nfr_2_redraw_only_when_display_changes`<br>`nfr_2_deadline_is_display_end_then_fade_frames_then_none`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | QAS-2-1〜QAS-2-5。描き直しの期限は自動テストでも確かめる。E-RD-4・E-TH-4 |
| NFR-3 | QAS | `key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` | QAS-3-1〜QAS-3-3。domain・app がファイル・ネットワークに触れられないことは自動テストで確かめる |
| NFR-4 | QAS | — | QAS-4-1〜QAS-4-3。E-ST-1 |
| NFR-5 | QAS | — | QAS-5-1・QAS-5-2（QAS-5-3 の Windows 10 は対象外。Q-8） |

### F1 キー入力の表示（key-display.md）

| ID | 確かめ方 | テスト | 手動・備考 |
|---|---|---|---|
| KEY-R-1 | 自動 | `key_r_1_key_r_2_main_key_shows_typed_char_or_key_name`<br>`key_r_4_caps_lock_on_follows_typed_char`<br>`key_r_1_function_keys_are_f1_to_f24` | — |
| KEY-R-2 | 自動＋手動 | `key_r_1_key_r_2_main_key_shows_typed_char_or_key_name`<br>`key_r_2_ime_on_shows_keys_not_conversion`<br>`key_r_4_caps_lock_on_follows_typed_char`<br>`key_r_2_q_key_11_character_key_without_char_uses_key_name`<br>`key_r_2_letter_key_name_is_uppercase` | MC-1（Shell が配列・Caps Lock から文字を求める部分） |
| KEY-R-3 | 自動 | `key_r_3_same_key_repeated_shows_each` | — |
| KEY-R-4 | 自動＋手動 | `key_r_4_modifier_and_key_make_one_item`<br>`key_r_4_shift_only_shows_typed_char`<br>`key_r_4_caps_lock_on_follows_typed_char`<br>`key_r_8_shift_item_is_replaced_by_typed_char` | MC-1（Shell が配列・Caps Lock から文字を求める部分） |
| KEY-R-5 | 自動 | `key_r_5_modifier_order_is_fixed`<br>`key_r_5_modifiers_are_ordered_regardless_of_insertion` | — |
| KEY-R-6 | 自動 | `key_r_6_each_key_under_modifier_is_new_item` | — |
| KEY-R-7 | 自動 | `key_r_7_added_modifier_joins_next_combo`<br>`key_r_7_partial_release_uses_remaining_modifiers`<br>`key_r_7_modifier_added_after_combo_is_not_shown_alone`<br>`key_r_10_key_after_mouse_is_new_combo`<br>`key_r_22_modifier_added_while_waiting_restarts_and_joins` | — |
| KEY-R-8 | 自動 | `key_r_8_modifier_shows_on_press_and_counts_from_release`<br>`key_r_8_modifier_item_is_replaced_by_combo`<br>`key_r_8_shift_item_is_replaced_by_typed_char`<br>`key_r_22_leftover_modifier_item_is_replaced_by_combo`<br>`key_r_23_alt_tab_three_times_shows_each_on_release`<br>`key_r_8_key_r_10_replace_and_remove_touch_only_held_items` | — |
| KEY-R-9 | 自動 | `key_r_9_added_modifier_updates_same_item`<br>`key_r_9_partial_release_keeps_item_and_label`<br>`key_r_9_added_modifier_restarts_seconds`<br>`key_r_22_does_not_apply_to_modifier_only_item` | — |
| KEY-R-10 | 自動 | `key_r_10_mouse_removes_modifier_item`<br>`key_r_10_removing_modifier_item_first_keeps_other_items`<br>`key_r_10_key_after_mouse_is_new_combo`<br>`key_r_22_no_leftover_after_modifier_and_mouse`<br>`key_r_8_key_r_10_replace_and_remove_touch_only_held_items` | — |
| KEY-R-11 | 自動＋手動 | `key_inv_5_auto_repeat_adds_nothing`<br>`key_r_11_hold_counts_up_seconds_in_one_item`<br>`key_r_11_release_freezes_seconds_and_starts_display_time`<br>`key_r_11_release_before_threshold_adds_no_seconds`<br>`key_r_11_seconds_start_exactly_at_threshold`<br>`key_r_11_auto_repeat_before_threshold_adds_no_seconds`<br>`key_r_11_combo_counts_from_main_key_press`<br>`key_r_11_modifier_only_item_counts_seconds`<br>`key_r_11_modifier_released_before_threshold_has_no_seconds`<br>`key_r_9_added_modifier_restarts_seconds`<br>`key_r_11_held_item_schedules_redraw_each_tenth`<br>`key_r_13_pushed_out_held_item_never_returns`<br>`key_r_21_merged_item_counts_from_added_key` | MC-3 |
| KEY-R-12 | 自動 | `key_r_11_release_freezes_seconds_and_starts_display_time`<br>`key_r_12_fades_after_display_time_then_disappears`<br>`key_r_12_combo_counts_from_main_key_release`<br>`key_r_22_leftover_main_key_becomes_new_item`<br>`ov_r_7_key_released_while_lost_is_released_at_snapshot`<br>`ov_r_7_modifier_released_while_lost_is_released` | — |
| KEY-R-13 | 自動 | `key_r_10_removing_modifier_item_first_keeps_other_items`<br>`key_r_13_up_to_capacity_nothing_is_removed`<br>`key_r_13_over_capacity_removes_oldest`<br>`key_r_13_mouse_label_shares_capacity`<br>`key_r_13_fading_item_counts`<br>`key_r_13_pushed_out_held_item_never_returns`<br>`key_r_21_no_merge_into_pushed_out_item`<br>`key_r_13_push_evicts_oldest_even_if_held` | — |
| KEY-R-14 | 自動 | `key_r_14_japanese_keys` | — |
| KEY-R-15 | 自動 | `key_r_15_entering_stop_removes_all_items`<br>`key_r_15_nothing_is_shown_while_stopped`<br>`key_r_18_modifier_held_across_stop_is_not_shown`<br>`key_r_18_key_pressed_while_stopped_is_not_shown`<br>`key_r_18_auto_repeat_across_stop_is_not_shown`<br>`key_r_23_nothing_is_shown_while_stopped` | — |
| KEY-R-16 | QAS | — | NFR-1。Raw Input で読むだけ（ADR-0004） |
| KEY-R-17 | 自動＋手動 | `key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` | Shell の側は NFR-3 の QAS |
| KEY-R-18 | 自動 | `key_r_18_release_of_key_pressed_before_launch_is_ignored`<br>`key_r_18_auto_repeat_of_key_pressed_before_launch_is_ignored`<br>`key_inv_9_modifier_held_before_launch_is_not_combined`<br>`key_r_18_modifier_held_across_stop_is_not_shown`<br>`key_r_18_key_pressed_while_stopped_is_not_shown`<br>`key_r_18_auto_repeat_across_stop_is_not_shown`<br>`key_r_23_release_of_key_pressed_before_launch_is_ignored`<br>`key_r_23_suppressed_modifier_does_not_count`<br>`ov_r_7_key_pressed_while_lost_is_suppressed` | — |
| KEY-R-19 | 自動 | `key_r_19_left_and_right_modifiers_are_the_same` | — |
| KEY-R-20 | 自動＋手動 | `key_r_20_items_are_listed_oldest_first` | 縦だけ（横は R2）。MC-2 |
| KEY-R-21 | 自動＋手動 | `key_r_21_key_added_to_long_held_item_merges`<br>`key_r_21_merged_item_counts_from_added_key`<br>`key_r_21_merges_from_threshold_exactly`<br>`key_r_21_fast_overlap_is_not_merged`<br>`key_r_21_three_keys_merge`<br>`key_r_21_merged_item_goes_last`<br>`key_r_21_no_merge_into_pushed_out_item`<br>`key_r_21_remove_newest_held_and_held_skip_released_items`<br>`pbt_11_key_inv_18_key_r_21_merge_only_into_long_held_item` | MC-4 |
| KEY-R-22 | 自動＋手動 | `key_r_22_key_inv_20_input_lost_cancels_leftover_wait`<br>`key_r_22_leftover_modifier_becomes_new_item`<br>`key_r_22_leftover_released_before_threshold_adds_nothing`<br>`key_r_22_leftover_main_key_becomes_new_item`<br>`key_r_22_leftover_of_chord`<br>`key_r_22_leftover_after_shift_release_uses_plain_char`<br>`key_r_22_leftover_modifier_item_is_replaced_by_combo`<br>`key_r_22_key_before_threshold_cancels_leftover`<br>`key_r_22_leftover_shown_in_other_held_item_is_not_added`<br>`key_r_22_no_leftover_after_modifier_and_mouse`<br>`key_r_22_modifier_added_while_waiting_restarts_and_joins`<br>`key_r_22_does_not_apply_to_modifier_only_item`<br>`key_r_23_leftover_alt_item_is_replaced_by_next_tab`<br>`key_r_23_no_leftover_when_modifier_is_shown_in_held_item`<br>`key_r_22_key_inv_19_modifier_merged_during_leftover_wait_cancels_it`<br>`pbt_12_key_inv_20_key_r_22_leftover_counts_from_since` | MC-4 |
| KEY-R-23 | 自動＋手動 | `key_r_23_alt_tab_three_times_shows_each_on_release`<br>`key_r_23_tapped_item_counts_from_release_without_seconds`<br>`key_r_23_leftover_alt_item_is_replaced_by_next_tab`<br>`key_r_23_win_tab`<br>`key_r_23_unpressed_release_without_modifier_shows_nothing`<br>`key_r_23_release_of_key_pressed_before_launch_is_ignored`<br>`key_r_23_suppressed_modifier_does_not_count`<br>`key_r_23_nothing_is_shown_while_stopped`<br>`key_r_23_no_leftover_when_modifier_is_shown_in_held_item` | MC-5（E-IN-8） |
| KEY-INV-1 | 自動 | `key_inv_1_expired_items_do_not_count_against_capacity`<br>`pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed` | — |
| KEY-INV-2 | 自動 | `key_inv_2_same_modifier_is_not_duplicated`<br>`pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed` | — |
| KEY-INV-3 | 自動 | `key_r_4_shift_only_shows_typed_char`<br>`pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed` | — |
| KEY-INV-4 | 自動 | `key_r_5_modifier_order_is_fixed` | — |
| KEY-INV-5 | 自動 | `key_inv_5_auto_repeat_adds_nothing`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| KEY-INV-6 | 自動 | `ov_r_7_key_still_held_stays_tracked`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| KEY-INV-7 | 自動 | `key_r_7_modifier_added_after_combo_is_not_shown_alone`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| KEY-INV-8 | 自動 | `key_r_9_partial_release_keeps_item_and_label`<br>`pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed` | — |
| KEY-INV-9 | 自動 | `key_inv_9_modifier_held_before_launch_is_not_combined`<br>`ov_r_7_modifier_released_while_lost_is_released`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| KEY-INV-10 | 自動 | `key_r_11_hold_counts_up_seconds_in_one_item`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | — |
| KEY-INV-11 | 自動 | `key_r_15_nothing_is_shown_while_stopped`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| KEY-INV-12 | QAS | — | NFR-1 |
| KEY-INV-13 | 自動＋手動 | `key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` | Shell の側は NFR-3 の QAS |
| KEY-INV-14 | 自動 | `key_r_10_removing_modifier_item_first_keeps_other_items`<br>`pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed` | — |
| KEY-INV-15 | 自動 | `key_r_11_release_freezes_seconds_and_starts_display_time`<br>`key_r_11_auto_repeat_before_threshold_adds_no_seconds`<br>`pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | — |
| KEY-INV-16 | 自動 | `key_r_4_shift_only_shows_typed_char`<br>`key_r_4_caps_lock_on_follows_typed_char` | — |
| KEY-INV-18 | 自動 | `key_r_21_merges_from_threshold_exactly`<br>`pbt_11_key_inv_18_key_r_21_merge_only_into_long_held_item` | — |
| KEY-INV-19 | 自動 | `key_r_22_leftover_main_key_becomes_new_item`<br>`key_r_22_key_inv_19_modifier_merged_during_leftover_wait_cancels_it`<br>`pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed` | — |
| KEY-INV-20 | 自動 | `key_r_22_key_inv_20_input_lost_cancels_leftover_wait`<br>`key_r_22_leftover_modifier_becomes_new_item`<br>`key_r_22_leftover_released_before_threshold_adds_nothing`<br>`pbt_12_key_inv_20_key_r_22_leftover_counts_from_since` | — |
| KEY-INV-21 | 自動 | `key_r_23_tapped_item_counts_from_release_without_seconds`<br>`key_r_23_unpressed_release_without_modifier_shows_nothing`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |

### F2 マウス操作の表示（mouse-display.md）

| ID | 確かめ方 | テスト | 手動・備考 |
|---|---|---|---|
| MOU-R-1 | 自動＋手動 | `mou_r_1_each_button_shows_label` | MC-6 |
| MOU-R-2 | 自動 | `mou_r_2_two_buttons_make_two_labels` | — |
| MOU-R-3 | 自動＋手動 | `mou_r_3_only_five_buttons_are_shown` | 型（`MouseButton`・`MouseInput`）。Shell の振り分けは MC-6 |
| MOU-R-4 | 自動 | `mou_r_4_held_label_stays`<br>`mou_r_4_released_label_disappears_after_display_and_fade`<br>`mou_r_11_wheel_label_disappears`<br>`mou_r_16_double_counts_display_time_from_second_release`<br>`ov_r_7_buttons_follow_snapshot` | — |
| MOU-R-5 | 自動 | `mou_r_5_modifier_with_click_and_wheel`<br>`mou_inv_3_label_keeps_modifiers_at_press`<br>`mou_r_16_same_modifiers_merge` | — |
| MOU-R-6 | 自動 | `mou_r_6_nothing_is_shown_while_stopped`<br>`mou_r_6_entering_stop_removes_labels`<br>`mou_r_13_release_after_stop_is_ignored`<br>`mou_r_16_click_across_stop_is_not_double` | — |
| MOU-R-7 | QAS | — | NFR-1 |
| MOU-R-8 | 自動＋手動 | `key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` | Shell の側は NFR-3 の QAS |
| MOU-R-9 | 自動＋手動 | `mou_r_9_cursor_move_is_not_an_input` | 型（`MouseButton`・`MouseInput`）。Shell の振り分けは MC-6 |
| MOU-R-10 | 自動 | `mou_r_10_repress_while_fading_adds_new_label`<br>`mou_r_16_interval_boundary` | — |
| MOU-R-11 | 自動＋手動 | `mou_r_11_wheel_directions`<br>`mou_r_11_wheel_label_disappears`<br>`mou_r_11_continuous_wheel_keeps_last_five`<br>`pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed` | MC-6 |
| MOU-R-12 | 自動 | `mou_r_12_only_combo_remains`<br>`mou_r_12_two_operations_leave_no_modifier_item` | — |
| MOU-R-13 | 自動 | `mou_r_13_release_of_button_pressed_before_launch_is_ignored`<br>`mou_r_13_release_after_stop_is_ignored`<br>`ov_r_7_buttons_before_snapshot_are_discarded_but_wheel_passes` | — |
| MOU-R-14 | 自動 | `mou_r_14_labels_share_display_list_in_order` | — |
| MOU-R-15 | 自動 | `mou_r_15_up_to_capacity_nothing_is_removed`<br>`mou_r_15_over_capacity_removes_oldest`<br>`mou_r_15_key_item_pushes_out_label`<br>`mou_r_15_pushed_out_held_label_never_returns`<br>`mou_r_11_continuous_wheel_keeps_last_five`<br>`mou_r_16_double_after_first_label_pushed_out_is_added` | — |
| MOU-R-16 | 自動＋手動 | `mou_r_16_second_press_within_spec_merges_into_double`<br>`mou_r_16_double_counts_display_time_from_second_release`<br>`mou_r_16_interval_boundary`<br>`mou_r_16_position_boundary`<br>`mou_r_16_other_button_between_breaks_double`<br>`mou_r_16_different_modifiers_do_not_merge`<br>`mou_r_16_same_modifiers_merge`<br>`mou_r_16_third_press_starts_new_click`<br>`mou_r_16_double_after_first_label_pushed_out_is_added`<br>`mou_r_16_q_mou_13_x_buttons_are_not_merged`<br>`mou_r_16_uses_spec_from_system`<br>`mou_r_16_click_across_stop_is_not_double`<br>`mou_r_16_click_across_input_lost_is_not_double`<br>`mou_r_16_rehold_newest_replaces_in_place_and_holds_again`<br>`mou_r_16_rehold_newest_ignores_items_already_gone` | MC-6 |
| MOU-INV-1 | 自動 | `mou_r_2_two_buttons_make_two_labels` | — |
| MOU-INV-2 | 自動 | `mou_r_4_held_label_stays`<br>`mou_r_15_pushed_out_held_label_never_returns`<br>`pbt_3_key_inv_8_14_19_mou_inv_2_held_items_are_pressed` | — |
| MOU-INV-3 | 自動 | `mou_inv_3_label_keeps_modifiers_at_press`<br>`mou_r_16_different_modifiers_do_not_merge`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| MOU-INV-4 | QAS | — | NFR-1 |
| MOU-INV-5 | 自動＋手動 | `key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` | Shell の側は NFR-3 の QAS |
| MOU-INV-6 | 自動 | `mou_r_6_nothing_is_shown_while_stopped`<br>`mou_r_6_entering_stop_removes_labels`<br>`mou_r_16_click_across_stop_is_not_double`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| MOU-INV-7 | 自動＋手動 | `mou_r_9_cursor_move_is_not_an_input` | Shell の振り分けは MC-6 |
| MOU-INV-8 | 自動 | `mou_r_4_released_label_disappears_after_display_and_fade`<br>`mou_r_11_wheel_label_disappears`<br>`pbt_4_nfr_2_key_inv_10_15_mou_inv_8_ov_r_3_4_deadlines_fade_and_expiry` | — |
| MOU-INV-9 | 自動 | `mou_r_13_release_after_stop_is_ignored`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| MOU-INV-10 | 自動 | `mou_r_15_up_to_capacity_nothing_is_removed`<br>`mou_r_15_over_capacity_removes_oldest`<br>`pbt_1_key_inv_1_2_3_15_mou_inv_10_frame_is_well_formed` | — |
| MOU-INV-11 | 自動 | `mou_r_16_second_press_within_spec_merges_into_double`<br>`pbt_2_key_inv_5_6_7_9_11_21_mou_inv_3_6_9_11_ov_r_2_inputs_change_only_what_they_should` | — |
| MOU-INV-12 | 自動 | `mou_r_16_different_modifiers_do_not_merge` | — |

### F3 アプリの操作と設定ウィンドウ（app-control.md）

| ID | 確かめ方 | テスト | 手動・備考 |
|---|---|---|---|
| APP-R-1 | 手動 | — | MC-7・MC-11 |
| APP-R-2 | 自動 | `app_r_2_starts_showing`<br>`app_inv_15_paused_state_is_not_saved` | — |
| APP-R-3 | 手動（未確認） | — | 入力の受け取りを始められない状態を実機で作っていない |
| APP-R-4 | 自動＋手動 | `app_r_4_second_instance_opens_settings_window`<br>`app_r_9_open_again_focuses_existing_window` | MC-9 |
| APP-R-5 | 自動＋手動 | `app_r_6_pause_from_tray_enters_stop`<br>`app_r_7_toggle_again_resumes`<br>`app_r_5_pause_from_settings_window`<br>`app_r_5_setting_the_current_state_changes_nothing` | MC-7 |
| APP-R-6 | 自動 | `app_r_6_pause_from_tray_enters_stop`<br>`app_r_7_input_while_paused_is_never_shown`<br>`app_r_5_pause_from_settings_window` | — |
| APP-R-7 | 自動 | `app_r_7_toggle_again_resumes`<br>`app_r_7_input_while_paused_is_never_shown` | — |
| APP-R-8 | 自動＋手動 | `app_inv_6_paused_state_is_not_drawn_in_overlay` | オーバーレイに出さないことは自動。トレイの見た目は MC-7 |
| APP-R-9 | 自動＋手動 | `app_r_4_second_instance_opens_settings_window`<br>`app_r_9_open_again_focuses_existing_window` | MC-10 |
| APP-R-10 | 自動 | `app_r_10_closing_settings_keeps_display_state` | — |
| APP-R-11 | 手動 | — | MC-8 |
| APP-R-12 | 手動 | — | MC-8。サインアウト・シャットダウンは未確認（E-MD-2） |
| APP-R-13 | 手動（未確認） | — | エクスプローラーの再起動 |
| APP-R-15 | 自動＋手動 | `app_r_4_second_instance_opens_settings_window` | 欄の中身は MC-10 |
| APP-R-16 | 手動 | — | MC-8 |
| APP-R-17 | QAS | — | NFR-4 |
| APP-R-18 | 手動 | — | MC-7 |
| APP-INV-1 | 手動 | — | MC-9（E-SI-1 のうち同時起動・別の利用者は未確認） |
| APP-INV-2 | 手動 | — | MC-7（作り直しは APP-R-13 で未確認） |
| APP-INV-3 | 自動 | `app_r_6_pause_from_tray_enters_stop`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APP-INV-4 | 自動＋手動 | `pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | MC-7（Shell が `Engine::is_paused` を読んで合わせる。`is_paused` が状態どおりなことは自動） |
| APP-INV-5 | 自動 | `app_r_9_open_again_focuses_existing_window`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APP-INV-6 | 自動 | `app_inv_6_paused_state_is_not_drawn_in_overlay` | — |
| APP-INV-7 | 自動 | `app_r_10_closing_settings_keeps_display_state`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APP-INV-8 | 手動 | — | MC-8 |
| APP-INV-10 | 手動 | — | MC-8 |
| APP-INV-11 | 自動 | `app_r_5_setting_the_current_state_changes_nothing`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APP-INV-12 | 手動 | — | MC-8 |
| APP-INV-13 | 手動 | — | MC-8 |
| APP-INV-14 | 手動 | — | MC-8 |
| APP-INV-15 | 自動 | `app_inv_15_paused_state_is_not_saved`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APP-INV-16 | QAS | — | NFR-4 |

### F4 見た目と位置の設定の R1 の部分（appearance.md）

| ID | 確かめ方 | テスト | 手動・備考 |
|---|---|---|---|
| APR-R-1 | 自動 | `apr_sc_1_text_size_above_range_stops_at_max`<br>`apr_sc_2_text_size_at_bounds_is_accepted`<br>`pbt_9_apr_r_1_2_apr_inv_1_text_size_input_stays_in_range` | — |
| APR-R-2 | 自動 | `apr_r_2_non_numeric_text_size_keeps_previous`<br>`pbt_9_apr_r_1_2_apr_inv_1_text_size_input_stays_in_range` | — |
| APR-R-3 | 自動 | `apr_sc_4_bottom_right_corner_is_offset_from_work_area`<br>`apr_sc_11_resolution_change_keeps_offset`<br>`apr_r_3_each_anchor_places_its_corner` | — |
| APR-R-4 | 自動 | `apr_sc_5_overlay_grows_away_from_anchor` | — |
| APR-R-5 | 自動 | `apr_sc_6_overlay_is_pushed_inside_work_area` | — |
| APR-R-6 | 自動 | `apr_sc_7_missing_monitor_falls_back_to_primary` | — |
| APR-R-7 | 自動 | `apr_sc_8_9_follow_monitor_detach_and_return` | — |
| APR-R-8 | 自動 | `apr_sc_10_sizes_follow_monitor_dpi` | — |
| APR-R-12 | 自動 | `apr_sc_18_larger_text_grows_from_anchor` | — |
| APR-R-15 | 自動 | `key_r_8_modifier_shows_on_press_and_counts_from_release`<br>`key_r_12_fades_after_display_time_then_disappears`<br>`mou_r_4_released_label_disappears_after_display_and_fade` | — |
| APR-R-16 | 自動 | `apr_sc_24_repress_during_fade_adds_new_item`<br>`apr_sc_41_stop_removes_held_and_fading_items`<br>`key_r_11_release_freezes_seconds_and_starts_display_time`<br>`mou_r_10_repress_while_fading_adds_new_label` | — |
| APR-R-17 | 自動 | `apr_r_3_each_anchor_places_its_corner`<br>`apr_sc_26_newer_item_is_below_and_aligned_to_anchor_side`<br>`apr_sc_70_top_left_grows_downward` | 縦だけ（横は R2） |
| APR-R-18 | 自動 | `apr_sc_51_r1_edit_changes_overlay_at_once` | R1 の部分（見本を出さず、表示中の項目にすぐ効く） |
| APR-R-19 | 自動＋手動 | `apr_sc_29_edit_writes_file_and_applies`<br>`apr_sc_30_close_keeps_edited_value`<br>`apr_sc_80_unchanged_value_is_not_written`<br>`apr_sc_84_save_failure_after_close_is_notified` | MC-10 |
| APR-R-20 | 自動＋手動 | `apr_sc_31_failed_save_notifies_and_keeps_applied_value`<br>`apr_sc_42_43_restart_shows_what_was_saved`<br>`apr_sc_84_save_failure_after_close_is_notified` | MC-10 |
| APR-R-22 | 自動 | `apr_sc_80_unchanged_value_is_not_written`<br>`apr_sc_33_no_file_starts_with_defaults`<br>`apr_r_22_document_syntax`<br>`apr_r_22_written_document_reads_back_same`<br>`apr_r_22_monitor_id_must_survive_a_line` | — |
| APR-R-23 | 自動 | `apr_sc_34_broken_file_starts_with_defaults_and_notifies`<br>`apr_r_23_broken_documents`<br>`pbt_7_apr_inv_1_2_apr_r_23_24_any_bytes_load_to_valid_settings`<br>`pbt_8_apr_r_23_24_ini_like_documents` | — |
| APR-R-24 | 自動 | `apr_sc_35_out_of_range_item_alone_falls_back`<br>`apr_r_24_wrong_type_values_fall_back_per_item`<br>`apr_sc_36_missing_items_are_defaults_without_warning`<br>`apr_sc_37_unknown_items_are_ignored`<br>`apr_r_22_document_syntax`<br>`pbt_7_apr_inv_1_2_apr_r_23_24_any_bytes_load_to_valid_settings`<br>`pbt_8_apr_r_23_24_ini_like_documents` | — |
| APR-R-25 | 自動 | `apr_sc_35_out_of_range_item_alone_falls_back` | — |
| APR-R-26 | 自動 | `apr_sc_38_written_document_contains_only_settings`<br>`pbt_6_adr_0008_apr_r_26_written_document_reads_back` | — |
| APR-R-27 | 自動＋手動 | `apr_sc_42_43_restart_shows_what_was_saved` | 終了の確認は MC-8 |
| APR-R-32 | 自動 | `apr_sc_26_newer_item_is_below_and_aligned_to_anchor_side`<br>`key_r_20_items_are_listed_oldest_first` | 縦だけ（横は R2） |
| APR-R-35 | 自動 | `apr_sc_81_items_beyond_work_area_height_are_not_drawn`<br>`apr_sc_82_items_exactly_filling_work_area_height_are_all_drawn`<br>`pbt_10_apr_inv_3_13_apr_r_35_placement_stays_in_work_area`<br>`apr_sc_85_item_one_px_wider_than_work_area_and_older_are_not_drawn`<br>`apr_sc_86_item_exactly_as_wide_as_work_area_is_drawn`<br>`apr_sc_87_newest_wider_than_work_area_is_drawn_alone_at_left_edge` | — |
| APR-INV-1 | 自動 | `apr_inv_1_text_size_out_of_range_cannot_be_made`<br>`pbt_7_apr_inv_1_2_apr_r_23_24_any_bytes_load_to_valid_settings`<br>`pbt_9_apr_r_1_2_apr_inv_1_text_size_input_stays_in_range` | — |
| APR-INV-2 | 自動 | `apr_r_24_wrong_type_values_fall_back_per_item`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model`<br>`pbt_7_apr_inv_1_2_apr_r_23_24_any_bytes_load_to_valid_settings` | — |
| APR-INV-3 | 自動 | `apr_sc_6_overlay_is_pushed_inside_work_area`<br>`apr_sc_81_items_beyond_work_area_height_are_not_drawn`<br>`pbt_10_apr_inv_3_13_apr_r_35_placement_stays_in_work_area`<br>`apr_sc_85_item_one_px_wider_than_work_area_and_older_are_not_drawn`<br>`apr_sc_87_newest_wider_than_work_area_is_drawn_alone_at_left_edge` | — |
| APR-INV-4 | 手動（未確認） | — | フォントがないときの置き換え（R1 のフォントは固定） |
| APR-INV-6 | 自動 | `apr_sc_30_close_keeps_edited_value`<br>`apr_inv_6_no_edit_without_settings_window`<br>`apr_sc_42_43_restart_shows_what_was_saved`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APR-INV-7 | 自動 | `apr_sc_38_written_document_contains_only_settings`<br>`pbt_5_app_inv_3_4_5_7_11_15_apr_inv_2_6_7_commands_follow_model` | — |
| APR-INV-8 | 手動（未確認） | — | E-RD-3 |
| APR-INV-9 | QAS | — | NFR-1 |
| APR-INV-11 | QAS | — | NFR-4。E-ST-1 |
| APR-INV-13 | 自動 | `apr_sc_26_newer_item_is_below_and_aligned_to_anchor_side`<br>`pbt_10_apr_inv_3_13_apr_r_35_placement_stays_in_work_area` | — |
| APR-SC-1 | 自動 | `apr_sc_1_text_size_above_range_stops_at_max` | — |
| APR-SC-2 | 自動 | `apr_sc_2_text_size_at_bounds_is_accepted` | — |
| APR-SC-4 | 自動 | `apr_sc_4_bottom_right_corner_is_offset_from_work_area` | — |
| APR-SC-5 | 自動 | `apr_sc_5_overlay_grows_away_from_anchor` | — |
| APR-SC-6 | 自動 | `apr_sc_6_overlay_is_pushed_inside_work_area` | — |
| APR-SC-7 | 自動＋手動 | `apr_sc_7_missing_monitor_falls_back_to_primary` | 設定ウィンドウの「代わりに主モニタ」の表示は MC-10 |
| APR-SC-8 | 自動 | `apr_sc_8_9_follow_monitor_detach_and_return` | — |
| APR-SC-9 | 自動 | `apr_sc_8_9_follow_monitor_detach_and_return` | — |
| APR-SC-10 | 自動 | `apr_sc_10_sizes_follow_monitor_dpi` | — |
| APR-SC-11 | 自動 | `apr_sc_11_resolution_change_keeps_offset` | — |
| APR-SC-18 | 自動 | `apr_sc_18_larger_text_grows_from_anchor` | — |
| APR-SC-22 | 自動 | `key_r_12_fades_after_display_time_then_disappears` | — |
| APR-SC-24 | 自動 | `apr_sc_24_repress_during_fade_adds_new_item` | — |
| APR-SC-25 | 自動 | `key_r_12_fades_after_display_time_then_disappears` | — |
| APR-SC-26 | 自動 | `apr_sc_26_newer_item_is_below_and_aligned_to_anchor_side` | — |
| APR-SC-29 | 自動 | `apr_sc_29_edit_writes_file_and_applies` | — |
| APR-SC-30 | 自動 | `apr_sc_30_close_keeps_edited_value` | — |
| APR-SC-31 | 自動 | `apr_sc_31_failed_save_notifies_and_keeps_applied_value` | — |
| APR-SC-33 | 自動 | `apr_sc_33_no_file_starts_with_defaults` | — |
| APR-SC-34 | 自動 | `apr_sc_34_broken_file_starts_with_defaults_and_notifies` | — |
| APR-SC-35 | 自動 | `apr_sc_35_out_of_range_item_alone_falls_back` | — |
| APR-SC-37 | 自動 | `apr_sc_37_unknown_items_are_ignored` | — |
| APR-SC-38 | 自動 | `apr_sc_38_written_document_contains_only_settings` | — |
| APR-SC-39 | QAS | — | NFR-1 |
| APR-SC-40 | 自動 | `key_r_8_modifier_shows_on_press_and_counts_from_release` | — |
| APR-SC-41 | 自動 | `apr_sc_41_stop_removes_held_and_fading_items` | — |
| APR-SC-42 | 自動＋手動 | `apr_sc_42_43_restart_shows_what_was_saved` | 終了の確認は MC-8 |
| APR-SC-43 | 自動＋手動 | `apr_sc_42_43_restart_shows_what_was_saved` | 終了の確認は MC-8 |
| APR-SC-51 | 自動 | `apr_sc_51_r1_edit_changes_overlay_at_once` | — |
| APR-SC-57 | 手動 | — | MC-8 |
| APR-SC-61 | QAS | — | NFR-4。E-ST-1 |
| APR-SC-62 | QAS | — | NFR-4。E-ST-1 |
| APR-SC-63 | QAS | — | NFR-4。E-ST-1 |
| APR-SC-64 | QAS | — | NFR-4。E-ST-1 |
| APR-SC-66 | 自動＋手動 | `key_r_20_items_are_listed_oldest_first` | 並べ方の欄がないことは MC-10 |
| APR-SC-70 | 自動 | `apr_sc_70_top_left_grows_downward` | — |
| APR-SC-80 | 自動 | `apr_sc_80_unchanged_value_is_not_written` | — |
| APR-SC-81 | 自動 | `apr_sc_81_items_beyond_work_area_height_are_not_drawn` | — |
| APR-SC-82 | 自動 | `apr_sc_82_items_exactly_filling_work_area_height_are_all_drawn` | — |
| APR-SC-83 | 手動 | — | MC-10（欄の確定は Shell） |
| APR-SC-84 | 自動＋手動 | `apr_sc_84_save_failure_after_close_is_notified` | MC-10（閉じる前の確定とメッセージボックスは Shell） |
| APR-SC-85 | 自動 | `apr_sc_85_item_one_px_wider_than_work_area_and_older_are_not_drawn` | — |
| APR-SC-86 | 自動 | `apr_sc_86_item_exactly_as_wide_as_work_area_is_drawn` | — |
| APR-SC-87 | 自動 | `apr_sc_87_newest_wider_than_work_area_is_drawn_alone_at_left_edge` | — |

## 性質のテストの扱い

R1 の不変条件ごとに、性質のテスト（TST-PBT。`crates/jockey-app/tests/properties.rs` の PBT-n）にしたか、しないならその理由を書く。domain・app の不変条件のうち、任意の入力列で確かめられるものはすべて性質にした。性質にしないのは、型・関数の形で守られて入力列によらないもの、確かめるにはモデルで実装を作り直すことになるもの、Shell・実機・品質の要求で決まり中心部分の入力列で表せないものである。性質にしないものも、上の表のシナリオのテスト・手動の確認・QAS で確かめる。

| 不変条件 | 性質にした（PBT-n）／しない理由 |
|---|---|
| KEY-INV-1 | PBT-1 |
| KEY-INV-2 | PBT-1 |
| KEY-INV-3 | PBT-1 |
| KEY-INV-4 | しない。`label` は状態を持たない純粋関数で、同じ引数に同じ表記を返すことは関数の形で決まり、入力列を変えても確かめることが増えない。修飾キーが押した順によらないことは `key_r_5_modifier_order_is_fixed`、表記の修飾キーが決まった順なことは PBT-1（KEY-INV-2）で確かめる |
| KEY-INV-5 | PBT-2 |
| KEY-INV-6 | PBT-2 |
| KEY-INV-7 | PBT-2（キーを離しても、押すのない離すのほかは項目が増えず表記も変わらない） |
| KEY-INV-8 | PBT-3 |
| KEY-INV-9 | PBT-2（ボタン・ホイールのラベルの修飾キーが、モデルが追跡している修飾キー〔離すまで使わないキーを除く〕とちょうど同じで、マウス操作の後も変わらない） |
| KEY-INV-10 | PBT-4 |
| KEY-INV-11 | PBT-2 |
| KEY-INV-12 | しない。Shell が Raw Input で読むだけであること（ADR-0004）で決まり、中心部分の入力列で表せない。QAS-1-2 で測る |
| KEY-INV-13 | しない。domain・app がファイル・ネットワークに触れられないことは構成（`no_std`・clippy の禁止）で守り、入力列によらない。`key_r_17_mou_r_8_core_crates_cannot_touch_files_or_network` と QAS-3-1 で確かめる |
| KEY-INV-14 | PBT-3 |
| KEY-INV-15 | PBT-1、PBT-4 |
| KEY-INV-16 | しない。入力される文字は Shell が配列・Shift・Caps Lock から求めて `KeyEvent` に入れ、中心部分は押した瞬間の値を使うだけなので、モデルで文字を求め直すと Shell の写しになる。中心部分は `key_r_4_shift_only_shows_typed_char`・`key_r_4_caps_lock_on_follows_typed_char`、Shell は MC-1 で確かめる |
| KEY-INV-18 | PBT-11 |
| KEY-INV-19 | PBT-3 |
| KEY-INV-20 | PBT-12（残ったキーをすべて離した後に足されないことは、押下中の項目が押しているキーだけを含むことを確かめる PBT-3 が兼ねる） |
| KEY-INV-21 | PBT-2 |
| MOU-INV-1 | しない。押下状態は押下を受け取ったボタンの集合で持ち、ボタンごとに入っている（`Pressed`）か入っていない（`Released`）かの 2 つしか表せない（型で守られる） |
| MOU-INV-2 | PBT-3 |
| MOU-INV-3 | PBT-2 |
| MOU-INV-4 | しない。Shell の入力の受け取り方（Raw Input、ADR-0004）で決まる。QAS-1-2 で測る |
| MOU-INV-5 | しない。KEY-INV-13 と同じ |
| MOU-INV-6 | PBT-2（表示停止中は何も出さず、停止の前に押したボタンの離しは何もせず、停止の後の最初の押下はダブルクリックにならない） |
| MOU-INV-7 | しない。カーソル移動を表す `MouseInput` がなく（型）、中心部分に届かない。Shell の振り分けは MC-6 |
| MOU-INV-8 | PBT-4 |
| MOU-INV-9 | PBT-2 |
| MOU-INV-10 | PBT-1 |
| MOU-INV-11 | PBT-2 |
| MOU-INV-12 | しない。ダブルクリックになるかはボタン・間隔・位置・修飾キー・間の操作で決まり、モデルで判定を作り直すと実装（`Click::pairs_with`）の写しになる。2 回目の押下の修飾キーがラベルに入ることは PBT-2（MOU-INV-3）、1 回目と修飾キーが違えばまとめないことは `mou_r_16_different_modifiers_do_not_merge`・`mou_r_16_same_modifiers_merge` で確かめる |
| APP-INV-1 | しない。Shell（二重起動の判定）で決まる。MC-9 |
| APP-INV-2 | しない。Shell（トレイアイコン）で決まる。MC-7 |
| APP-INV-3 | PBT-5 |
| APP-INV-4 | PBT-5（`Engine::is_paused`。トレイの見た目は Shell で MC-7） |
| APP-INV-5 | PBT-5 |
| APP-INV-6 | しない。`Frame` に一時停止を表す値がなく（型）、表示停止中の表示列は空（PBT-2）なので、出す手段がない。`app_inv_6_paused_state_is_not_drawn_in_overlay` で確かめる |
| APP-INV-7 | PBT-5 |
| APP-INV-8 | しない。Shell（終了の処理）で決まる。MC-8 |
| APP-INV-10 | しない。Shell（トレイメニューと終了の確認）で決まる。MC-8 |
| APP-INV-11 | PBT-5 |
| APP-INV-12 | しない。Shell（終了の確認）で決まる。MC-8 |
| APP-INV-13 | しない。Shell（終了の確認）で決まる。MC-8 |
| APP-INV-14 | しない。Shell（終了の確認）で決まる。MC-8 |
| APP-INV-15 | PBT-5（書く文書は値だけで決まり、それを読んで起動し直すと表示中で始まる） |
| APP-INV-16 | しない。Shell のファイル・レジストリの扱いで決まる（NFR-4）。QAS-4-1〜QAS-4-3 で測る |
| APR-INV-1 | PBT-7、PBT-9 |
| APR-INV-2 | PBT-5、PBT-7 |
| APR-INV-3 | PBT-10 |
| APR-INV-4 | しない。フォントの有無は Shell（DirectWrite）で決まる。手動（未確認） |
| APR-INV-6 | PBT-5 |
| APR-INV-7 | PBT-5 |
| APR-INV-8 | しない。Shell（オーバーレイのウィンドウの形式）で決まる。手動（未確認、E-RD-3） |
| APR-INV-9 | しない。Shell のスレッドの分け方で決まる（NFR-1）。QAS で測る |
| APR-INV-11 | しない。Shell のファイルの扱いで決まる（NFR-4）。QAS-4-1〜QAS-4-3 で測る |
| APR-INV-13 | PBT-10 |

## R2/R3（未実装）

R1 に含めないので、この表の対象にしない。実装する反復で上の表に移す。

- overview.md：OV-R-8（設定の方針。R2 の F4 の設定項目に展開する）。OV-R-9 の横の並べ方。
- key-display.md：KEY-INV-17（並べ方によらない表示列。R1 は縦だけ）。KEY-R-20 の横の部分。
- appearance.md：APR-R-9〜11、APR-R-13、APR-R-14、APR-R-18（見本）、APR-R-21、APR-R-28〜31、APR-R-33、APR-R-34、APR-INV-5、APR-INV-10、APR-INV-12、APR-SC-3、APR-SC-12〜17、APR-SC-19〜21、APR-SC-23、APR-SC-27、APR-SC-28、APR-SC-32、APR-SC-36、APR-SC-44〜50、APR-SC-52〜56、APR-SC-58〜60、APR-SC-65、APR-SC-67〜69、APR-SC-71〜79。
  - このうち R1 の作りで先に確かめているもの：APR-SC-3 は文字サイズの欄で（`apr_r_2_non_numeric_text_size_keeps_previous`）、APR-SC-36・APR-SC-56・APR-R-31 は R1 のファイルの足りない項目を既定値にすることで（`apr_sc_36_missing_items_are_defaults_without_warning`）。
- input-grouping.md（F5、R2）・privacy.md（F6、R3）：すべて。

## 要件に結びつかないテスト

| テスト | 理由 |
|---|---|
| `arc_hc_engine_uses_only_flows_frame_event_and_shared`、`arc_hc_flows_do_not_call_each_other`（`crates/jockey-app/tests/architecture.rs`） | 要件ではなく、採用した原則 ARC-HC の境界（構成 6 節・10 節）を守る検査。名前は原則 ID で始める |
| `arc_vs_domain_modules_depend_only_on_allowed_modules`、`arc_vs_every_domain_module_is_checked`（`crates/jockey-domain/tests/architecture.rs`） | 同じく ARC-VS の境界の検査。後者は、検査の表から domain のモジュールが漏れていないことを確かめる |

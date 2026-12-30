# Aura 21.0.0.28.138 — what changed for this client

Artifact: `Muse from Meta_v21.0.0.28.138_apkpure.com.apk` (baseline: `20.0.0.12.143`)
取得: `apk-dl get com.facebook.aura`（APKPure 経由、2026-12-31）

## Changed

### Manifest

- versionName `20.0.0.12.143` -> `21.0.0.28.138`、versionCode `1062501718` -> `1062601821`
- minSdk 29、targetSdk 36 は変化なし
- permissions 76 -> 80
  - added `android.permission.CREDENTIAL_MANAGER_SET_ORIGIN`
  - added `android.permission.SCHEDULE_EXACT_ALARM`
  - added `android.permission.USE_FULL_SCREEN_INTENT`
  - added `android.permission.WRITE_SETTINGS`
- activities 28 -> 28（+1 / -1）
  - added `com.facebook.aura.commands.alarm.AlarmRingActivity`
  - removed `com.meta.harbor.internal.sheet.CheckoutSheetActivity`
- services 42 -> 42、providers 6 -> 6
- receivers 34 -> 37
  - added `com.facebook.aura.commands.timer.TimerFireReceiver`
  - added `com.facebook.aura.commands.alarm.ExactAlarmPermissionReceiver`
  - added `com.facebook.push.fcm.TrustedFirebaseInstanceIdReceiver`

### New capability: alarms, timers, reminders

`commands.alarm` と `commands.timer` のパッケージが加わり、端末側でアラーム・タイマー・リマインダーを鳴らす経路が入った。権限もそれに対応する。文字列には `ALARM_SET` / `ALARM_LIST` / `ALARM_DISMISS` / `ALARM_REREGISTER`、`settings.open` の `alarms_reminders` パネルがある。これらは端末上で動くエージェントの道具で、CLI から直接叩く REST 経路ではない。

### New API paths

21.0 の dex に新しく現れた経路。

- `api/models/list`
- `api/migration/export` / `api/migration/import`
- `api/experiences/availability` / `details` / `events`
- `api/avatar/asset-eligibility`

`api/models/list` は `/model` とは別物で、アカウントが切り替えられるモデルの一覧。CLI はこれを `muse models` として実装した。

## Unchanged

- クライアントが実際に呼ぶ経路のうち、`chat/stream`、`fs/list`、`approvals`、`fs/stat`、`fs/write` などは 21.0 の dex にも存在する
- `delta.*` のストリーミングイベント、ヘッダ定数（`X-API-Version` = `1.0.0`、`x-request-id`、`Authorization`）は両版に存在
- 手書き protobuf のフィールド名（`service`、`payload`、`reset`、`verb`、`framing`）は両版に存在

## Not established

21.0 の APK は dex 5 本・文字列 184,136 個で、20.12 の dex 8 本・308,673 個より小さい。クラス数も 51,153 対 83,109 で、ビルド間の難読化・統合の差が大きい。このため「21.0 に無い文字列」を機能削除の証拠として扱わない。実際 `/fs/search`、`/api/identity`、`/api/hatch/vm/wake` は 21.0 の dex から見えないが、サーバ側に経路が残っているかは dex では決まらない。

ライブ実測は未了。このホストの保存済みセッションが `401 hatchAdmissionInvalidated` を返し、`ping` と `rpc` が `bootstrap page did not expose gatewayUrl` で止まる。`muse models` の実応答も未取得で、表の列は複数形の候補キーを許容する実装にしてある。

## Verdict

追加された経路のうち `api/models/list` を `muse models`（CLI）と `muse_models`（MCP）として実装した。既存経路のコードに変更は要らない。動的確認だけがログイン待ち。

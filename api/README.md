# Re:versi — API

Re:versiの盤面探索を担うバックエンドです。画面と同じJSON形式で入力を受け、最短手順と反転差分を返します。このページはHTTP契約とAPI側の開発案内です。

[アプリの起動・共通設定](../README.md) · [画面の開発](../spa/README.md) · [全体設計](../docs/ARCHITECTURE.md)

コマンドはリポジトリのルートで実行します。APIだけ起動する場合は`npm run dev:api`を使います。

## 入力

JSON本文は64KiBまで、`Content-Type: application/json`を指定します。

| フィールド | 意味 |
| --- | --- |
| `N` | 4〜100の偶数 |
| `board` | N行・各N文字。`n`＝空き、`b`＝黒、`w`＝白。`.`・`B`・`W`も受け付ける |
| `max_states` | 同期探索でのみ指定可能。1〜500,000の作業量上限 |

入力例はアプリ共通の[examples/](../examples/)を参照してください。

## 非同期探索

画面はこのAPIで探索を開始し、進捗を取得します。全サイズで、最短解または到達不可能が確定するまで継続します。

| メソッド・パス | 動作 |
| --- | --- |
| `POST /api/v1/searches` | `N`と`board`で開始。受付時は202、すでに完了していれば200 |
| `GET /api/v1/searches/{id}` | 状態、進捗、完了結果を取得 |
| `DELETE /api/v1/searches/{id}` | 協調的キャンセルを依頼。202を返す |

```sh
curl -H 'Content-Type: application/json' \
  --data-binary @examples/four.json http://127.0.0.1:8080/api/v1/searches
```

返された`id`を使って取得・キャンセルします。

```sh
curl http://127.0.0.1:8080/api/v1/searches/探索ID
curl -X DELETE http://127.0.0.1:8080/api/v1/searches/探索ID
```

| ジョブ応答 | 内容 |
| --- | --- |
| `id` | 起動ごとの接頭辞を含む識別子 |
| `status` | `queued` / `running` / `completed` / `cancelled` / `failed` |
| `reused` | 進行中のジョブ、または確定結果の再利用 |
| `progress` | `phase`、`horizon`、`stats`。経過時間と作業量を含む |
| `result` | 完了時は下記の探索結果。未完了・キャンセル時は`null` |
| `error` | 処理失敗時の説明。それ以外は`null` |

同じ盤面の継続探索は同じジョブを共有します。共有中のジョブをキャンセルすると、その計算を待つすべての利用者に反映されます。実行中のキャンセルはソルバーが停止してから`cancelled`になります。HTTP接続の切断だけでは計算を止めません。

## 同期探索

`POST /api/v1/solve`は探索結果を待って返します。

```sh
curl -H 'Content-Type: application/json' \
  --data '{"N":4,"board":["nbnn","nbbn","nbwn","nnnn"],"max_states":100000}' \
  http://127.0.0.1:8080/api/v1/solve
```

`max_states`を省略・`null`にすると、8×8以下では完了まで継続し、10×10以上では100,000回を上限とします。全サイズで進捗・キャンセルを使う場合は非同期APIを利用してください。

## 共通の探索結果

非同期の`result`と同期の応答本文は同じ形式です。

```json
{
  "status": "found",
  "N": 4,
  "initial_board": ["nnnn", "nwbn", "nbwn", "nnnn"],
  "steps": [
    { "player": "b", "kind": "place", "row": 0, "col": 1, "flipped": [[1, 1]] }
  ],
  "counts": { "turns": 1, "placements": 1, "passes": 0 },
  "stats": {
    "expanded_states": 1, "stored_states": 2, "work_units": 2,
    "sat_conflicts": 0, "sat_decisions": 0, "sat_horizons": 0,
    "elapsed_ms": 0.1, "cache_hit": false
  }
}
```

統計値は例です。座標はすべて0始まりで、`flipped`は`[行, 列]`の配列です。パスは`{"player":"w","kind":"pass"}`です。`initial_board`から差分を順に適用して再生し、逆向きに適用して巻き戻します。

| `status` | 意味 |
| --- | --- |
| `found` | 最短手順を確定。初期配置なら0手 |
| `unreachable` | 合法な手順が存在しないことを確定 |
| `limit_reached` | 上限付き探索が未完了。到達不可能とは区別する |

未成功時は`steps: []`、`counts: null`です。`work_units`は累計盤面登録数とSAT競合数の合計で、`max_states`と比較します。SAT判断数は別の診断値です。上限付きSATには判断数・時間による制限もあり、未完了は`limit_reached`になります。[探索方式と統計](../docs/SEARCH.md)に詳細をまとめています。

## 保持・同時実行・エラー

- CPU計算枠は既定1、`OTHELLO_WORKERS=1〜8`で変更します。計算はブロッキングスレッドで実行し、ヘルスチェックは並行して応答します。
- 非同期の新規受付は、登録された実行・待機ジョブが合計8件以上なら429です。重複依頼は既存の計算へ接続します。
- ジョブは128件まで保持します。API再起動や保持件数の超過で失効したIDは404です。
- 8×8以下の証明済み結果をLRU 128件・JSON換算16MiBまで再利用します。未確定結果はキャッシュしません。
- `stats.cache_hit=true`の結果は`elapsed_ms=0`で、他のカウンターは元の計算の値です。ジョブの`progress.stats.elapsed_ms`は受付からの経過時間です。

HTTPエラーは`{"error":{"code":"invalid_request","message":"説明"}}`で返します。

| HTTP | 状況 |
| --- | --- |
| 400 / 422 | JSON・入力値が不正 |
| 413 / 415 | 本文サイズ超過 / Content-Typeが不正 |
| 404 / 405 | 未知のパス・失効ID / メソッドが不正 |
| 409 | 同期で待っていた共有ジョブがキャンセルされた |
| 429 | CPU枠・待機枠がない |
| 500 | 内部エラー |

`GET /api/health`は`status: "ok"`と、`limits.max_board_size: 100`、`limits.max_states: 500000`、`limits.complete_max_board_size: 100`を返します。CORSは[共通設定](../README.md#配信と設定)で指定した画面のOriginへ許可します。

## バックエンドの開発

`npm run test:api`でルール・最短性・API契約を、`npm run check:api`でClippyを確認します。ソースはドメイン・探索・HTTP・入力・CLIに分け、150行程度を目安とします。[責務と依存関係](../docs/ARCHITECTURE.md)を参照してください。

探索本体はRustライブラリとCLIからも利用できます。[CLI・ライブラリの案内](../docs/CLI.md)と、[同梱SATアダプター](native-sat/README.md)に詳細があります。

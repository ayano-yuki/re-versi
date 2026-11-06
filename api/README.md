# Rust API

このフォルダーはルートのCargoワークスペースに属します。探索ライブラリと既存CLIを保持し、AxumのHTTPアダプターを追加しています。

リポジトリのルートから:

```sh
npm run dev:api
```

通常のRust環境では`cargo run --release --bin othello-api`でも起動できます。開発スクリプトは、必要な場合に利用可能なNixのCリンカーを検出します。SATエンジンの静的リンクにはC99コンパイラーとアーカイバーも必要です。make・CMake・libclangは不要です。ソース変更後は起動済みのAPIを再起動してください。

## GET /api/health

```json
{
  "status": "ok",
  "service": "othello-api",
  "version": "0.1.0",
  "limits": { "max_board_size": 100, "max_states": 500000 }
}
```

## POST /api/v1/solve

`Content-Type: application/json`を指定します。本文の上限は64KiBです。

```json
{
  "N": 4,
  "board": ["nbnn", "nbbn", "nbwn", "nnnn"],
  "max_states": 100000
}
```

- `N`: 4〜100の偶数。
- `board`: N行、それぞれN文字。`n`は空き、`b`は黒、`w`は白。`.`・`B`・`W`も受け付けます。
- `max_states`: 1〜500000。省略時は100000。**盤面の累計登録数＋SAT競合数**を共有する探索量の上限です。ビーム候補、後続探索、反復深化の再訪も含みます。

成功時:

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
    "sat_conflicts": 0, "sat_decisions": 0, "sat_horizons": 0, "elapsed_ms": 0.1
  }
}
```

上の統計値は例です。`row`・`col`・`flipped`はすべて**0始まり**です。各`flipped`は`[行, 列]`です。パスは`{"player":"w","kind":"pass"}`となり、盤面を変えません。

`initial_board`に順番に着手・反転を適用すると目標になります。巻き戻す場合は置いたマスを空きに戻し、`flipped`を相手の色に戻します。

業務結果はHTTP 200で返します:

| status | 意味 |
| --- | --- |
| `found` | 最短手順を確定。初期盤面なら`steps`は空で`turns`は0 |
| `unreachable` | 合法な手順が存在しない |
| `limit_reached` | 探索上限に到達し、到達可能かは未確定 |

未成功時は`steps: []`、`counts: null`です。`elapsed_ms`は探索に要した時間です。`stored_states`は盤面登録数、`sat_conflicts`は制約探索の競合数、`work_units`はその合計です。`sat_decisions`は別の診断値で、SATには残り競合予算の16倍の判断数制限と90秒の期限もあります。期限による未完了も`limit_reached`です。

`max_states: 500000`で、8×8・60石が全黒の[入力例](examples/black60.json)は最短57手（着手56回・パス1回）、[全白64石](examples/white64.json)は最短60手（パス0回）を返します。探索方式と最短性の根拠は[DENSE_BOARDS.md](docs/DENSE_BOARDS.md)を参照してください。

[黒白4分割の入力例](examples/quadrants.json)も最短60手（パス0回）で解けます。SATを併用するため、単色盤面より時間がかかります。方式・単位の変更・研究資料は[SYMBOLIC_SEARCH.md](docs/SYMBOLIC_SEARCH.md)を参照してください。

[四隅と中央4石が白の入力例](examples/white_islands.json)は、同じ上限500,000で最短61手（パス1回）を返します。途中局面を利用する探索と最短性の根拠・計測は[FRONTIER_SEARCH.md](docs/FRONTIER_SEARCH.md)を参照してください。

## エラー

```json
{ "error": { "code": "invalid_request", "message": "Nは4〜100の偶数にしてください" } }
```

| HTTP | 状況 |
| --- | --- |
| 400 / 422 | JSONや入力値が不正 |
| 413 | 本文が64KiBを超える |
| 415 | Content-Typeが不正 |
| 429 | 別の探索を実行中 |
| 404 / 405 | パス・HTTPメソッドが不正 |
| 500 | 内部エラー |

APIは同時に1探索を受け付けます。CPU処理をTokioのブロッキングスレッドへ分離し、探索中も他のHTTPリクエストに応答します。ブラウザーを閉じても、受け付け済みの探索は上限または完了まで実行します。

待ち受けとCORSはルートREADMEの環境変数で設定します。許可OriginへのCORSヘッダーは返しますが、CORSは認証機能ではありません。

## 責務

- `src/domain/`: 盤面とゲームのルール。
- `src/application/`: 最短探索と探索上限。
- `src/infrastructure/`: CLI用JSON入力。
- `src/http/`: HTTPルーティング、入力検証、応答への変換。
- `src/bin/othello-api.rs`: サーバーの設定と起動。
- `src/main.rs` / `src/presentation/`: 従来のCLI。

HTTPテストは`tests/http_api.rs`と`tests/http_transport.rs`です。探索本体のテストと独立して、JSON契約、差分、上限、CORS、同時実行、本文サイズを検証します。

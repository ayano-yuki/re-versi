# Re:versiの設計

[アプリの案内](../README.md) · [API仕様](../api/README.md) · [画面の開発](../spa/README.md)

Re:versiでは、入力した目標盤面から最短の合法手順を探索し、結果を一手ずつ再生します。この資料では、入力・探索・再生をつなぐ処理と各実装の責務を説明します。

```mermaid
flowchart LR
  UI[Vue: 盤面入力と再生] -->|JSONの目標盤面| API[Rust HTTP API]
  API --> JOB[ジョブ管理と確定結果キャッシュ]
  JOB --> SEARCH[最短手順の探索]
  SEARCH --> RULES[オセロのルール]
  SEARCH --> SAT[同梱Kissat]
  API -->|手順と反転差分| UI
  CLI[CLIとRustライブラリ] --> SEARCH
```

## フォルダーと依存関係

| 場所 | 責務 |
| --- | --- |
| `api/src/domain/` | 盤面・プレイヤー・合法手・反転・強制パス・終局 |
| `api/src/application/` | 最短探索、キャンセル、進捗、手順の復元 |
| `api/src/http/` | HTTP契約、入力検証、ジョブ管理、結果の変換 |
| `api/src/infrastructure/` | CLI・ライブラリ向けJSON入力 |
| `api/src/presentation/` | CLIの引数・出力・終了コード |
| `api/native-sat/` | CソルバーとのFFI、監視・解放・ビルド |
| `spa/src/` | 入力・ジョブ操作・盤面描画・手順再生 |
| `examples/` | 画面・API・CLI・テストで使う共通JSON |
| `scripts/` | アプリの起動・検証・計測 |
| `docs/` | アプリ全体の設計・探索・計測資料 |

HTTPとCLIはアプリケーション・ドメインへ依存します。ドメインはserde、HTTP、探索方式へ依存しません。`Board::from_json`は入力アダプター側で実装し、公開窓口の`api/src/lib.rs`から利用できます。自作のソースは1ファイル150行程度を目安に分割します。

## 探索の内部

| 場所 | 担当 |
| --- | --- |
| `application/complete.rs` / `control.rs` | 全サイズの完了探索、協調キャンセル、進捗スナップショット |
| `application/packed/` | 8×8以下の黒白ビットボード、合法手、ビーム、0-1 BFS、完全DFS |
| `packed/target.rs` / `stability.rs` / `relaxation.rs` | 目標に対する安全な枝刈り、確定石、色・配置の到達上界 |
| `application/endgame.rs` | 最後の着手の必要条件と最短手数の下限 |
| `application/frontier.rs` / `packed/frontier.rs` | 到達済みの局面・合法な経路と、同じ手数・石数の候補集合 |
| `application/symbolic/plan.rs` / `schedule.rs` | 手数・手番・着手・パスの制約を組み立てる |
| `symbolic/state.rs` / `rays.rs` / `transition.rs` | 状態と8方向の反転を表すCNF回路 |
| `symbolic/frontier.rs` / `model.rs` | 途中局面を丸ごと選択し、経路を復元・独立再生 |
| `symbolic/reachability.rs` / `stability.rs` / `symmetry.rs` | 証明可能な追加制約と初手の対称性削減 |
| `symbolic/budget.rs` / `run.rs` / `continuous.rs` | 上限付き・継続SATの実行、統計、結果の区別 |
| `application/large/` | 10×10以上の隣接表、差分更新・取り消し、明示スタックの反復深化 |

復元用モデルは、選択変数とその経路を一緒に保持して対応の取り違えを避けます。SATの回路・変数順は探索性能へ影響するため、責務分割で不用意に並べ替えません。方式と最短性の根拠は[SEARCH.md](SEARCH.md)にまとめます。

## HTTPと画面の連携

| 場所 | 担当 |
| --- | --- |
| `http/request.rs` / `routes.rs` | 入力検証と同期探索 |
| `http/jobs/routes.rs` | 非同期の開始・進捗取得・キャンセル |
| `http/jobs/registry.rs` | 目標・探索方法による重複排除、識別子、受付・保持件数 |
| `http/jobs/job.rs` / `status.rs` / `view.rs` | 状態遷移、待機通知、応答DTO |
| `http/jobs/worker.rs` | CPU枠の取得、ブロッキング計算、終了処理 |
| `http/cache.rs` | 証明済み結果だけを再利用する容量・件数付きLRU |
| `http/service.rs` / `steps.rs` | 探索呼び出し、手順・反転差分のDTO |
| `spa/src/services/` | API通信、JSON書き出し、再接続情報 |
| `spa/src/composables/` | 入力・探索・再生の状態管理 |
| `spa/src/domain/` | 入力検証、編集、描画、再生差分 |

HTTP接続の終了と計算の終了を分け、再読み込みでは既存のジョブへ再接続します。待ち行列とCPU枠を別々に管理し、重複依頼は計算を共有します。キャッシュとジョブの契約は[API仕様](../api/README.md)に集約します。

初期盤面と手順の応答データは不変の共有スライスに保持し、結果取得・キャッシュ再利用で全配列を複製しません。統計は応答ごとに保持して再利用フラグを分離します。進行中の探索は盤面ごとに索引を持ち、照合・終了処理で盤面をコピーしません。

画面はCanvasと仮想化した手順一覧を使います。APIの差分を適用・取り消すため、各局面の盤面コピーを保存しません。表示と操作の詳細は[画面の開発](../spa/README.md)を参照してください。

## 検証と外部コード

Rustでは通常ルールの配列実装を参照にし、ビット演算・差分更新を照合します。独立BFSとの最短性照合、強制パス、不可能性、キャンセル、ジョブ共有・再利用、HTTP契約を検証します。

`api/tests/http_support/`はAPI結果の再生・差分検証を、`api/tests/support/`は参照探索を共有します。テストデータは`examples/`を参照し、バックエンドから画面のソースへ依存しません。Playwrightでは同じ入力を画面で編集・探索・再生します。

KissatはライブラリのCソースと依存ヘッダーを保持し、未使用のCLI用ファイルを除外します。MITライセンスとNoto Sans JPのSIL Open Font Licenseを同梱します。必要な上流コードとライセンスはアプリ側の小ファイル分割の対象に含めません。FFIと上流の扱いは[SATアダプター](../api/native-sat/README.md)に記載します。

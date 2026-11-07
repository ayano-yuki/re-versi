# Re:versiのCLIとRustライブラリ

[アプリの案内](../README.md) · [API仕様](../api/README.md) · [探索方式](SEARCH.md)

Re:versiの探索機能を、標準入力やRustコードから呼び出せます。このページのコマンドはプロジェクトのルートで実行します。

## CLI

```sh
cargo run --release --bin othello-sequence -- < examples/one_move.json
cargo run --release --bin othello-sequence -- --max-states 50000 < examples/hundred.json
```

入力はAPIと共通の`{"N":4,"board":["nbnn","nbbn","nbwn","nnnn"]}`です。CLIのNは4以上の偶数です。文字・行数の規則は[APIの入力](../api/README.md#入力)に従います。

CLIは上限付き探索を使い、`--max-states`の既定値は500,000です。盤面の累計登録数とSAT競合数の合計を制限し、統計は標準エラーへ出力します。制約と計測方法は[SEARCH.md](SEARCH.md)と[BENCHMARKS.md](BENCHMARKS.md)を参照してください。

```text
最短手順: 1 手（着手 1 回、パス 0 回）
1. 黒: 1 2
到達盤面:
.B..
.BB.
.BW.
....
```

CLIの表示座標は1始まりです。終了コードは、成功0、到達不可能1、入力エラー2、上限到達・未確定3です。`--help`で引数を確認できます。

## 上限付きのライブラリ呼び出し

```rust
use othello_sequence::{Board, SearchOutcome, shortest_sequence};

fn main() -> Result<(), othello_sequence::InputError> {
    let target = Board::from_json(r#"{
        "N": 4,
        "board": ["nbnn", "nbbn", "nbwn", "nnnn"]
    }"#)?;
    match shortest_sequence(&target, 500_000)? {
        SearchOutcome::Found { actions, .. } => println!("{actions:?}"),
        SearchOutcome::Unreachable { .. } => println!("到達不可能"),
        SearchOutcome::LimitReached { .. } => println!("未確定"),
    }
    Ok(())
}
```

## 完了まで継続するライブラリ呼び出し

```rust
use othello_sequence::{Board, Completion, SearchControl, complete_sequence};

fn main() -> Result<(), othello_sequence::InputError> {
    let control = SearchControl::default();
    let target = Board::initial(8)?;
    match complete_sequence(&target, &control)? {
        Completion::Found { actions, .. } => println!("{actions:?}"),
        Completion::Unreachable { .. } => println!("到達不可能"),
        Completion::Cancelled { .. } => println!("キャンセル"),
    }
    Ok(())
}
```

`SearchControl::cancel`で停止を依頼し、`progress`で状態を取得できます。別スレッドから共有する場合は`Arc<SearchControl>`を使います。完了時間の上限はありません。

ライブラリの座標はAPIと同じ0始まりです。`GameState::legal_actions`で合法手を列挙し、`GameState::apply`で手順を再生できます。通常の開発・検証はアプリ共通の`npm run test:api`と`npm run check:api`を使用します。

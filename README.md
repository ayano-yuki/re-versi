# オセロ盤面の最短再現手順

Rust 1.88以降向けの実装です。4以上の偶数Nについて、通常の初期配置から指定したN×N盤面に到達する、最短の合法手順を探索します。JSON入力には`serde`と`serde_json`を使います。

## ルールと手数

- 黒から開始し、黒白が交互に着手します。
- 初期配置は、中央の左上・右下が白、右上・左下が黒です。
- 上下左右と斜めの8方向で、挟んだ相手の石をすべて反転します。
- 自分に合法手がなく、相手に合法手がある場合だけパスします。双方が置けなくなったら終局します。
- **着手もパスも1手**として最短化します。目標盤面に到達した時点で終了し、その時点の手番は問いません。

目標にK個の石があれば、着手回数は必ずK−4回です。石が空きマスに戻ることはないためです。したがって、着手だけを手数とする場合は、到達するすべての手順が同じ長さです。この実装では、その中でパスを含めた総手数も最小にします。

## 実行

```sh
cargo run --release -- < api/examples/one_move.json
```

入力はJSONオブジェクトです。`N`は盤面サイズ、`board`は各行を表す文字列の配列です。`n`は空き、`b`は黒、`w`は白です。`board`の行数と各行のマス数は、それぞれNと一致させてください。従来の盤面文字`.`・`B`・`W`も使用できます。

```json
{
  "N": 4,
  "board": [
    "nbnn",
    "nbbn",
    "nbwn",
    "nnnn"
  ]
}
```

8×8の入力例は[api/examples/target.json](api/examples/target.json)です。この例は中央の初期石があるマスを空きに指定しているため、通常ルールでは到達不可能と判定します。

出力例（座標は1始まりの「行 列」）:

```text
最短手順: 1 手（着手 1 回、パス 0 回）
1. 黒: 1 2
到達盤面:
.B..
.BB.
.BW.
....
```

終了コードは、成功が0、到達不可能が1、入力エラーが2、探索上限到達が3です。探索統計は標準エラーに出力します。

## 探索アルゴリズム

状態は「盤面と次の手番」です。目標がK石なら着手回数はK−4回に固定されるため、最短手順の探索をパス回数の最小化に置き換えます。

```text
着手の探索コスト = 0
パスの探索コスト = 1
総手数 = (K − 4) + 最小パス回数
```

8×8以下は**0-1 BFS**を使い、着手の候補は両端キューの先頭、パスは末尾へ追加します。10×10以上は、許可するパス数を0から増やす**反復深化探索**を使います。どちらもパス回数の少ない順に探索するため、成功した手順は総手数も最短です。

4×4・6×6・8×8では、黒と白をそれぞれ`u64`で表し、合法手・反転をビット演算で計算します。盤面ごとの配列確保・コピーをなくし、候補も固定長バッファーに格納します。

10×10以上では盤面をその場で更新・復元し、石に隣接する空きマスだけから合法手を探します。重複検査用の状態は目標の石があるマスだけを2ビットで記録し、キャッシュ量を制限します。探索は明示的なフレームを使い、手順が長くても関数の再帰を使いません。

目標が空きのマスへの着手は枝刈りします。ビット演算版では、目標の配置上、将来も反転できない石の色が違う場合も枝刈りします。単なる色の不一致では枝刈りせず、候補の着手順だけを調整します。合法手とパスの判定には、枝刈り前の盤面全体の合法手を使います。

100×100でも同じJSON形式を使います。実行できる100×100・12手の例:

```sh
cargo run --release -- < api/examples/hundred.json
```

一般の盤面では状態数が非常に大きくなります。任意の100×100盤面の最短解を短時間で得られる保証はありません。累計探索状態数の上限は既定で500,000です。大きい盤面では反復深化中の再訪もこの上限に含めます。「保存」統計は累計登録数で、現在メモリに保持している盤面数ではありません。詳しくは[LARGE_BOARDS.md](api/docs/LARGE_BOARDS.md)を参照してください。

```sh
cargo run --release -- --max-states 2000000 < target.json
```

上限到達は「到達不可能」と区別して返します。最短性を確定できた手順だけを成功として返します。

## ライブラリとしての使用

```rust
use othello_sequence::{Board, SearchOutcome, shortest_sequence};

let target = Board::from_json(r#"{
    "N": 4,
    "board": ["nbnn", "nbbn", "nbwn", "nnnn"]
}"#)?;
match shortest_sequence(&target, 500_000)? {
    SearchOutcome::Found { actions, .. } => println!("{actions:?}"),
    SearchOutcome::Unreachable { .. } => println!("到達不可能"),
    SearchOutcome::LimitReached { .. } => println!("探索未完了"),
}
# Ok::<(), othello_sequence::InputError>(())
```

ライブラリの座標は0始まりです。`GameState::legal_actions`で合法手を列挙し、`GameState::apply`で手順を再生できます。

## 検証

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

責務分割と依存関係は[ARCHITECTURE.md](api/docs/ARCHITECTURE.md)を参照してください。各Rustファイルは150行以下を目安にしています。

変更前後の計測では、8×8・18着手のケースが20.455 msから3.225 msになりました。条件と全結果は[BENCHMARKS.md](api/docs/BENCHMARKS.md)を参照してください。

同じ盤面での速度測定（5回の中央値、プロセス起動と入出力を含む）:

```sh
cargo build --release
python3 scripts/benchmark.py --output /tmp/othello-benchmark.json
```

## HTTP API

```sh
cargo run --release --bin othello-api
```

ヘルスチェックは`GET /api/health`、最短探索は`POST /api/v1/solve`です。
契約と設定は[api/README.md](api/README.md)を参照してください。

## Vue SPA

APIを起動したまま、別ターミナルで実行します。

```sh
npm ci
npm run dev:spa
```

盤面編集、JSON入力、最短手順の再生に対応しています。使い方と責務は[spa/README.md](spa/README.md)を参照してください。

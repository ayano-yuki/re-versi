# Re:versi

指定したオセロ盤面に至る最短の合法手順を探し、一手ずつ再生するアプリです。

[API仕様](api/README.md) · [画面の開発](spa/README.md) · [アプリの設計](docs/ARCHITECTURE.md)

## はじめる

Rust 1.88以降、Node.js 24以降、npm、C99コンパイラーとアーカイバーが必要です。以降のコマンドは、すべてプロジェクトのルートで実行します。

```sh
npm ci
npm run dev
```

- 画面: <http://127.0.0.1:5173>
- APIの稼働確認: <http://127.0.0.1:8080/api/health>

初回はAPIのコンパイルを待ってから画面を開いてください。API未接続の表示が残る場合は再読み込みします。`Ctrl+C`でアプリの開発プロセスを停止できます。

Rustのコードを変更した後はアプリを再起動してください。

## 使い方

1. 4〜100の偶数サイズを選び、盤面上に黒・白の石を配置します。起動時は標準の8×8初期配置です。
2. 「完了まで継続」または「探索量を指定」を選び、最短手順を探索します。
3. 再生ボタン、スライダー、手順リストで各局面を確認します。

クリック・ドラッグのほか、矢印キーとスペース／Enterで石を置けます。JSON入力・書き出し、再生速度・表示倍率の変更にも対応しています。

JSONでは`N`にサイズ、`board`にN行の文字列を指定します。`n`は空き、`b`は黒、`w`は白です。

```json
{
  "N": 4,
  "board": ["nbnn", "nbbn", "nbwn", "nnnn"]
}
```

入力例は[examples/](examples/)に集約しています。[一手の盤面](examples/one_move.json)、[パスのある4×4](examples/four.json)、[100×100・12手の盤面](examples/hundred.json)を画面・API・CLIで共通に使えます。

## 探索と保存

中央4石・黒番開始の通常ルールです。合法手がない場合だけパスし、着手とパスをそれぞれ1手として最短化します。

「完了まで継続」は全サイズで利用できます。進捗と経過時間を表示し、キャンセルも可能です。同じタブで再読み込みすると、サーバーで続いている探索に再接続します。ジョブはメモリ上のため、APIの再起動では失われます。

任意の盤面が短時間で解ける保証はありません。「探索量を指定」で上限に達した結果は、到達不可能とは区別して表示します。[探索方式と最短性](docs/SEARCH.md)を参照してください。

## 開発と検証

| コマンド | 対象 |
| --- | --- |
| `npm run dev` | アプリを起動 |
| `npm run test:api` | ルール・探索・HTTP APIのRustテスト |
| `npm run check:api` | RustのClippy |
| `npm test` | 画面の入力・再生のテスト |
| `npm run build` | Vueの型チェックと本番ビルド |
| `npm run test:e2e` | 起動中のアプリを実ブラウザーで検証 |

ブラウザーテストの初回は`npx playwright install chromium`を実行します。LinuxではPlaywrightのOS依存ライブラリも必要です。編集・最短手順・強制パス・100×100・エラー・キャンセル・再接続・モバイル表示を検証します。

## 配信と設定

`npm run build`で生成した`spa/dist/`を配信し、`/api`をRust APIへ転送します。画面とAPIを別Originで配信する場合は、ビルド時の`VITE_API_BASE_URL`とAPIの`OTHELLO_CORS_ORIGINS`を設定します。

| 環境変数 | 既定値 | 用途 |
| --- | --- | --- |
| `OTHELLO_BIND` | `127.0.0.1:8080` | APIの待ち受け |
| `OTHELLO_WORKERS` | `1` | 同時計算数。1〜8 |
| `OTHELLO_CORS_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` | 許可する画面のOrigin |
| `VITE_API_BASE_URL` | `/api` | 画面から接続するAPIのベースURL |
| `OTHELLO_BASE_URL` | `http://127.0.0.1:5173` | ブラウザーテストの対象 |

開発中の`/api`はViteが8080番へ転送します。APIの環境変数は起動コマンドに渡し、画面の設定は[spa/.env.example](spa/.env.example)を参考に`spa/.env.local`へ記述します。

## 構成と資料

```text
api/          探索・ルール・HTTP API・CLI
spa/          盤面入力・ジョブ操作・手順再生
examples/     アプリ共通の入力例・回帰テストデータ
scripts/      アプリの起動・検証・計測ツール
docs/         アプリ共通の設計・探索・計測資料
```

- [APIの契約とバックエンド開発](api/README.md)
- [画面の構成とフロントエンド開発](spa/README.md)
- [責務・依存関係・アプリ全体のデータフロー](docs/ARCHITECTURE.md)
- [探索方式・最短性・計算量の制約・参照研究](docs/SEARCH.md)
- [実測値と再測定方法](docs/BENCHMARKS.md)
- [同じ探索機能を使うCLI・Rustライブラリ](docs/CLI.md)

# kifu. — オセロ盤面リプレイ

目標のオセロ盤面から最短の合法手順を探し、VueのSPAで一手ずつ再生するアプリです。**1つのGitリポジトリ**の中で、Rust APIとVue SPAをフォルダーで分離しています。

```text
api/                 Rustの探索ライブラリ・HTTP API・CLI・テスト
spa/                 Vue 3 + TypeScript + Vite のSPA
scripts/             APIとSPAの起動用スクリプト
Cargo.toml           Rustワークスペース
package.json         npmワークスペース
```

## 起動

Rust 1.88以降、Node.js 24以降、npm、C99コンパイラーとアーカイバーが必要です。

```sh
npm ci
npm run dev
```

- SPA: <http://127.0.0.1:5173>
- APIヘルスチェック: <http://127.0.0.1:8080/api/health>

初回はRust APIのコンパイルに時間がかかります。APIの起動後、SPA左下の接続ボタンで接続状態を再確認できます。`Ctrl+C`で両方を停止します。

個別に起動する場合:

```sh
npm run dev:api
npm run dev:spa
```

## SPAでできること

- 4〜100の偶数サイズの盤面を編集。黒・白・消しゴムでクリック／ドラッグ入力。
- 矢印キーで編集位置を動かし、スペースまたはEnterで描画。
- `N`と`board`を持つJSONの貼り付け、入力検証、JSON書き出し。
- 8×8・6手、パスを含む4×4・11手、100×100・12手のサンプル。
- 前後移動、先頭／末尾移動、自動再生、速度変更、スライダー移動。
- 手順のクリック、着手位置の強調、石数・探索状態数・時間の表示。
- 100×100向けの表示拡大と、長い手順リストの表示範囲の絞り込み。

盤面はCanvasで描画します。再生は着手・反転の差分を適用／取り消すため、全手順分の盤面コピーを保持しません。日本語フォントはSIL Open Font Licenseで同梱しています。

## API

```sh
curl http://127.0.0.1:8080/api/v1/solve \
  -H 'Content-Type: application/json' \
  --data '{"N":4,"board":["nbnn","nbbn","nbwn","nnnn"],"max_states":100000}'
```

入力・応答の契約は[api/README.md](api/README.md)を参照してください。APIの座標は0始まりです。

APIは同時に1探索を実行し、探索を別スレッドへ分離します。探索中もヘルスチェックに応答します。別の探索が実行中なら429を返します。

## 検証

```sh
npm run test:api
npm run check:api
npm test
npm run build
```

ブラウザーの連携テストは、APIとSPAを起動した状態で実行します。

```sh
npx playwright install chromium
npm run test:e2e
```

LinuxではPlaywrightが必要とするOSライブラリも必要です。テストには編集・再生・パス・100×100・入力エラー・探索上限・ネットワークエラー・モバイル表示を含みます。

`npm run build`は`spa/dist/`を出力します。Rust APIは静的ファイルを配信しません。静的ホスティングからAPIへ接続する場合は、`spa/.env.example`を参考に`VITE_API_BASE_URL`を設定してビルドします。

## 環境変数

| 変数 | 既定値 | 用途 |
| --- | --- | --- |
| `OTHELLO_BIND` | `127.0.0.1:8080` | APIの待ち受け |
| `OTHELLO_CORS_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` | 許可するOriginのカンマ区切りリスト |
| `VITE_API_BASE_URL` | `/api` | SPAから呼ぶAPIのベースURL |
| `OTHELLO_BASE_URL` | `http://127.0.0.1:5173` | ブラウザーテストの対象 |

開発時はViteが`/api`を8080番へ転送します。APIの環境変数は起動コマンドに渡してください。SPAの環境変数は`spa/.env.local`にも設定できます。

## 設計と制約

- [Rustの責務分割](api/docs/ARCHITECTURE.md)
- [Vue SPAの責務分割](spa/README.md)
- [100×100の探索方式と制約](api/docs/LARGE_BOARDS.md)
- [密な8×8の探索と最短性の根拠](api/docs/DENSE_BOARDS.md)
- [黒白混在盤面のSAT探索・上限の単位・参照研究](api/docs/SYMBOLIC_SEARCH.md)
- [速度・メモリの計測結果](api/docs/BENCHMARKS.md)
- [従来のCLIの使い方](api/docs/CLI.md)

中央4石・黒番開始の通常ルールです。着手とパスをそれぞれ1手として最短化します。任意の100×100盤面の最短解を短時間で発見できる保証はありません。探索上限に達した場合は「到達不可能」と区別して未完了を返します。

各ソースファイルは150行程度を目安に、ドメイン、探索、HTTP、入力・表示、再生処理を分離しています。

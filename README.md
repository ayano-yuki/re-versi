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

初回はRust APIのコンパイルに時間がかかります。APIの起動後、SPAを再読み込みしてください。`Ctrl+C`で両方を停止します。

個別に起動する場合:

```sh
npm run dev:api
npm run dev:spa
```

## SPAでできること

- 標準の8×8初期配置から始め、4〜100の偶数サイズの盤面を編集。黒・白・消しゴムでクリック／ドラッグ入力。
- 矢印キーで編集位置を動かし、スペースまたはEnterで描画。
- `N`と`board`を持つJSONの貼り付け、入力検証、JSON書き出し。
- 前後移動、先頭／末尾移動、自動再生、速度変更、スライダー移動。
- 手順のクリック、着手位置の強調、石数・探索状態数・時間の表示。
- 100×100までの完了探索、進捗表示、キャンセル、再読み込み後の再接続。
- 100×100向けの表示拡大と、長い手順リストの表示範囲の絞り込み。

盤面はCanvasで描画します。再生は着手・反転の差分を適用／取り消すため、全手順分の盤面コピーを保持しません。日本語フォントはSIL Open Font Licenseで同梱しています。

## API

```sh
curl http://127.0.0.1:8080/api/v1/solve \
  -H 'Content-Type: application/json' \
  --data '{"N":4,"board":["nbnn","nbbn","nbwn","nnnn"],"max_states":100000}'
```

入力・応答の契約は[api/README.md](api/README.md)を参照してください。APIの座標は0始まりです。

APIは既定で同時に1探索を計算し、探索を別スレッドへ分離します。完了探索は非同期APIで全サイズに対応し、待機・進捗取得・キャンセルもできます。同じ盤面の進行中の依頼は計算を共有し、証明済みの結果を再利用します。探索中もヘルスチェックに応答します。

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

完了探索では、進捗・キャンセル・再読み込み後に同じジョブへ戻ること・結果の再利用も検証します。

`npm run build`は`spa/dist/`を出力します。Rust APIは静的ファイルを配信しません。静的ホスティングからAPIへ接続する場合は、`spa/.env.example`を参考に`VITE_API_BASE_URL`を設定してビルドします。

## 環境変数

| 変数 | 既定値 | 用途 |
| --- | --- | --- |
| `OTHELLO_BIND` | `127.0.0.1:8080` | APIの待ち受け |
| `OTHELLO_WORKERS` | `1` | 同時計算数。1〜8。増やすとCPU・メモリの使用量も増える |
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
- [全サイズを完了まで継続するAPI・SPAと完全探索](api/docs/COMPLETE_SEARCH.md)
- [速度・メモリの計測結果](api/docs/BENCHMARKS.md)
- [完了探索と未計算・計算済みAPIの追加計測](api/docs/API_BENCHMARKS.md)
- [不可能性の早期判定と目標へ向かう探索の改善](api/docs/PRUNING.md)
- [従来のCLIの使い方](api/docs/CLI.md)

中央4石・黒番開始の通常ルールです。着手とパスをそれぞれ1手として最短化します。完了探索は最短解または到達不可能の確定まで継続し、全サイズで利用できます。任意の盤面を短時間で解く保証はありません。明示的な上限付き探索は、上限到達を「到達不可能」と区別して未完了を返します。ジョブはAPIの再起動で失われます。

各ソースファイルは150行程度を目安に、ドメイン、探索、HTTP、入力・表示、再生処理を分離しています。

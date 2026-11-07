# Re:versi — フロントエンド

Re:versiの盤面入力・探索操作・棋譜再生を担うVue 3 / TypeScriptの画面です。最短手順は同じアプリのRust APIが計算し、画面はJSON契約に従って表示します。

[アプリの起動・共通設定](../README.md) · [API仕様](../api/README.md) · [全体設計](../docs/ARCHITECTURE.md)

このページのコマンドも、リポジトリのルートで実行します。

## 画面の開発

依存関係の導入は[アプリの起動手順](../README.md#はじめる)に従います。画面だけ起動する場合は`npm run dev:spa`を使います。開発中と`vite preview`の`/api`は8080番のAPIへ転送します。

```sh
npm test
npm run build
```

`npm test`はNode.js標準のテストランナーで入力検証と再生の差分・巻き戻しを、`npm run build`はVueの型と本番ビルドを確認します。APIと画面を起動した状態の`npm run test:e2e`では、アプリ全体の操作をPlaywrightで検証します。

本番の出力先は`spa/dist/`です。配信・CORS・`VITE_API_BASE_URL`は[共通設定](../README.md#配信と設定)にまとめています。

## 状態と責務

| 場所 | 担当 |
| --- | --- |
| `src/domain/` | JSON入力、盤面の編集、描画、再生差分の適用・取り消し |
| `src/services/transport.ts` | 共通HTTP通信とエラー変換。JSON本文のある通信だけContent-Typeを付与 |
| `src/services/api.ts` / `jobs.ts` | APIの稼働確認、同期探索、ジョブの開始・取得・キャンセル |
| `src/services/pendingSearch.ts` | 同じタブで再接続するための探索ID・入力の保持 |
| `src/composables/workspace.ts` | 入力・探索・再生状態の連携 |
| `src/composables/useSolver.ts` | 探索方法、接続状態、結果・エラー |
| `src/composables/useSearchJob.ts` | ジョブのポーリング、キャンセル、再接続 |
| `src/composables/usePlayback.ts` | 再生速度・位置・タイマー |
| `src/components/` / `src/styles/` | 操作部品と表示 |

表示コンポーネントはワークスペースをinjectし、ルールや探索を重複実装しません。盤面を変更すると古い再生結果を破棄し、探索中は入力を無効にします。

## 大きい盤面と継続探索

盤面はCanvasで描画し、10,000個のDOM要素を生成しません。再生は1枚の`Uint8Array`へ差分を適用するため、全手順分の盤面コピーを持ちません。長い手順リストは表示範囲の周辺だけをDOMに展開します。

全サイズで「完了まで継続」と「探索量を指定」を選べます。継続探索はAPIのジョブとして実行し、進捗・経過時間・キャンセルを表示します。`sessionStorage`には探索IDと入力を保存し、再読み込み後に同じ計算へ再接続します。ジョブの保持・失効は[API仕様](../api/README.md#保持同時実行エラー)に従います。

入力例はアプリ共通の[examples/](../examples/)を使います。ブラウザーテストも同じファイルを読み、画面側にサンプルの複製を持ちません。

## 同梱フォント

Noto Sans JPをWOFF2で同梱し、外部のフォント配信サービスへ接続しません。[SIL Open Font License](public/fonts/OFL.txt)を同じフォルダーに保持します。文字のサブセット化はせず、全17,936グリフを残しています。

TTFからの変換にはFontTools 4.68.0 / Brotli 1.2.1を使用しました。再生成する場合は、用意した原本のパスを指定します。変換ツールは通常の起動・ビルドには不要です。

```sh
uv run --no-project --with fonttools==4.68.0 --with brotli==1.2.1 \
  python -m fontTools.ttLib.woff2 compress /path/to/noto-sans-jp.ttf \
  -o spa/public/fonts/noto-sans-jp.woff2
```

変換方法は[FontTools公式のWOFF2説明](https://fonttools.readthedocs.io/en/latest/ttLib/woff2.html)を参照してください。配信サイズと検証内容は[計測資料](../docs/BENCHMARKS.md)に記載しています。

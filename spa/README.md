# Vue SPA

Vue 3・TypeScript・Viteで作成した、盤面入力と手順再生のSPAです。API・SPAは同じGitリポジトリ内にあり、HTTPのJSON契約で連携します。

ルートで`npm ci`を実行した後:

```sh
npm run dev:spa
npm test
npm run build
```

開発中の`/api`は`http://127.0.0.1:8080`へプロキシします。`vite preview`にも同じプロキシを設定しています。本番は`VITE_API_BASE_URL`を指定してビルドするか、Webサーバーで`/api`をRust APIへ転送してください。

## 責務

| ディレクトリ | 責務 |
| --- | --- |
| `src/domain/board.ts` | 盤面の入力検証、正規化、編集、座標、石数 |
| `src/domain/replay.ts` | 着手差分の適用・取り消しとシーク |
| `src/domain/draw.ts` | Canvas描画とポインター座標変換 |
| `src/services/` | HTTP通信とJSONダウンロード |
| `src/composables/workspace.ts` | 編集・探索・再生の状態の連携と提供 |
| `src/composables/useSolver.ts` | API接続状態、探索リクエスト、上限・結果・エラー・実行中状態 |
| `src/composables/useSearchJob.ts` | 非同期ジョブの取得、進捗、キャンセル、再接続 |
| `src/composables/usePlayback.ts` | 再生タイマー、速度、再生位置 |
| `src/components/` | サイドバー、盤面、入力、手順リスト、再生操作、統計 |
| `src/styles/` | 共通、レイアウト、各パネル、盤面、操作、レスポンシブ表示 |

`BoardCanvas`は盤面と操作をprops／emitで受け渡します。表示コンポーネントはワークスペースをinjectし、ドメイン処理を直接実装しません。

`workspace`は入力の読み取り、探索開始時の再生停止、結果を受けた表示切り替えを`useSolver`に渡します。`useSolver`はHTTP呼び出しと探索状態を管理し、盤面の編集や再生手順を直接操作しません。

## 大きい盤面

盤面を10,000個のDOM要素には展開せず、Canvasで描画します。再生は1枚の`Uint8Array`を差分更新し、各手の盤面スナップショットを作りません。

手順一覧は表示範囲と周辺だけをDOMに展開します。表示倍率を上げると、盤面の領域内でスクロールできます。

目標盤面を変更すると前の探索結果と再生状態を破棄します。探索中は入力を無効化し、結果と目標が食い違うことを防ぎます。

全サイズで探索方法を選べます。「完了まで継続」は探索量・時間の上限なしで最短解を確定するまで続きます。大きい盤面では非常に長くかかる場合があるため、進捗・経過時間の表示とキャンセルに対応します。「探索量を指定」も選べます。同じタブの再読み込みでは`sessionStorage`にある探索IDと入力から状況を再取得します。接続が切れた場合も「探索状況を再取得」で確認できます。APIプロセスを再起動した場合は新しい探索が必要です。

## 検証

`npm test`は入力検証と再生の差分・巻き戻しを検証します。`npm run build`はVueの型チェックと本番ビルドです。

APIとSPAを起動した状態で`npm run test:e2e`を実行すると、Playwrightで編集、探索、再生、パス、JSON出力、大きい盤面、エラー表示、モバイルを確認します。

## フォント

`public/fonts/`にNoto Sans JPとSIL Open Font Licenseを同梱しています。日本語の表示に外部のフォント配信サービスは使いません。

API契約は[../api/README.md](../api/README.md)を参照してください。

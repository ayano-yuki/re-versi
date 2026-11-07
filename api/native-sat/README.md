# Native SAT adapter

Kissat 4.0.4（MIT）を静的リンクする、探索から独立した小さなアダプターです。
公開APIは安全なRustで、FFIポインターと終了コールバックの寿命を内部に閉じます。

`vendor/kissat/src`は[公式リリース rel-4.0.4](https://github.com/arminbiere/kissat/releases/tag/rel-4.0.4)
の未改変のCソースです。版とライセンスは同じフォルダーに記録しています。
上流のソースにはアプリ側の1ファイル150行の目安を適用せず、更新可能な形で保持します。

Cargoの`cc`クレートでコンパイルし、make・CMake・libclangや実行時の外部コマンドは使いません。
C99対応コンパイラーとアーカイバーが必要です。初回ビルド時もネットワークからソースを取得しません。

上流4.0.4では登録された終了コールバックが既存の停止判定点から呼ばれません。
ビルド時に`OUT_DIR`へソースをコピーし、`terminate.h`の検証済みの1箇所へ
`patches/othello_termination_poll.h`を組み込みます。追跡中の上流ソースは変更しません。
`METRICS`を有効にし、ソルバー自身の確保メモリを監視します。

`solve_monitored`は同じCDCL探索を継続し、進捗、キャンセル、メモリ目安を扱います。
RustコールバックのパニックはC境界で捕捉し、登録を解除してからRust側で再開します。
終了済みのKissatを再度solveする使い方は提供しません。

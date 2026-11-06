# Native SAT adapter

Kissat 4.0.4（MIT）を静的リンクする、探索から独立した小さなアダプターです。
公開APIは安全なRustで、FFIポインターと終了コールバックの寿命を内部に閉じます。

`vendor/kissat/src`は[公式リリース rel-4.0.4](https://github.com/arminbiere/kissat/releases/tag/rel-4.0.4)
の未改変のCソースです。版とライセンスは同じフォルダーに記録しています。
上流のソースにはアプリ側の1ファイル150行の目安を適用せず、更新可能な形で保持します。

Cargoの`cc`クレートでコンパイルし、make・CMake・libclangや実行時の外部コマンドは使いません。
C99対応コンパイラーとアーカイバーが必要です。初回ビルド時もネットワークからソースを取得しません。

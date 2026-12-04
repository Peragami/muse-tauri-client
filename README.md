# Muse Tauri v0.1.0（非公式・個人用）

ブラウザ版 Muse（muse.ai）を WebView2 で開く Windows 向け Tauri アプリです。
ログインは muse.ai の通常画面で本人が行います。トークンの抜き出しや内部APIの利用はしません。

Chrome拡張「Muse Folders」v0.4 のフォルダ機能を、初期化スクリプトでページに注入する形で内蔵しています。

- フォルダ情報の保存先：このアプリの WebView 内 localStorage のみ（拡張版とは別データ。Museのサーバーには送りません）
- 割り当てキー：チャットの href があればそれ、無ければタイトル文字列（拡張版と同じ既知の制限：タイトル変更で未分類に戻ることがあります）
- フォルダ機能の挙動は拡張 v0.4 と同一です。拡張側で未解決だった「📁ボタンの表示がうまくいっていない」件もそのまま引き継いでいます（このアプリ固有の問題か切り分け可能）

## ビルドに必要なもの（ノートPC側）

1. Node.js LTS — https://nodejs.org/
2. Rust（rustup） — https://rustup.rs/
   - インストール時に既定の stable / MSVC を選ぶ
3. Visual Studio 2022 Build Tools — ワークロード「C++ によるデスクトップ開発」
   - https://visualstudio.microsoft.com/ja/downloads/ の「Visual Studio 用ツール」から
4. WebView2 ランタイム — Windows 11 には通常プリインストール済み

初回ビルドは Rust クレートのダウンロードとコンパイルで時間がかかります（目安 10〜30分）。

## ビルドと実行

```powershell
cd C:\!_myfile\kakutyou\muse-tauri-client
npm install
npm run dev     # 開発実行（そのままアプリが起動する）
npm run build   # 配布用ビルド
```

ビルド成果物：

- 実行ファイル：`src-tauri\target\release\muse-tauri.exe`
- インストーラ：`src-tauri\target\release\bundle\nsis\` と `...\bundle\msi\`

## 構成

- `src-tauri/src/main.rs` — ウィンドウ作成（外部URL = muse.ai）と注入スクリプト組み立て
  - `chrome.storage.local` → `localStorage` のシムを注入してから拡張のスクリプトを流す
- `injected/content.js` / `injected/content.css` — フォルダ機能本体（拡張 v0.4 から移植）
- `src/index.html` — プレースホルダ（実際の画面は main.rs が muse.ai を直接開くため表示されません）

## 注意

- Muse 側の画面アップデートでフォルダ機能が動かなくなることがあります。そのときは拡張版と共通の `injected/` を直します
- このアプリは非公式の個人用ラッパーです。公式の Windows アプリではありません

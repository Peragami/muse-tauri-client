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

## 起動時アップデート（v0.1.1〜）

- 起動時に GitHub Releases（Peragami/muse-tauri-client）の `latest.json` を確認し、新しい署名済みリリースがあれば自動でダウンロード・適用して再起動します（Tauri updater、installMode=passive）
- 確認に失敗した場合（オフライン／リリース未公開）はそのまま起動します
- 署名の秘密鍵はむぜのVMの `~/workspace/muse-tauri-client/updater-keys/updater.key`（パスワードなし）に保管し、リポジトリには入れません。公開鍵は `src-tauri/tauri.conf.json` の `plugins.updater.pubkey` です。秘密鍵を失うとアップデート署名ができなくなります

### 新バージョンの出し方

1. `src-tauri/tauri.conf.json`・`src-tauri/Cargo.toml`・`package.json` の version を上げる
2. Windows向けに署名付きでビルドする（環境変数 `TAURI_SIGNING_PRIVATE_KEY` に秘密鍵ファイルの中身、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` は空）
3. 生成されたインストーラ系アーティファクト（.nsis.zip / .msi.zip と各 .sig）と `latest.json` を GitHub Release（タグ = vX.Y.Z）に添付する
4. 次回起動時から各PCのアプリが自動で更新される

### 配布形式（TwinCord と同じ zip 形式）

- リリースの本命アセットは `MuseTauri.zip`（中身: `muse-tauri.exe` + `README.txt`）。解凍して exe を起動するだけ
- セットアップ exe（`MuseTauri_X.Y.Z_x64-setup.exe` と .sig）と `latest.json` は自動更新用に併せて置く

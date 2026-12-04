// Muse Tauri — unofficial personal Windows client (wrapper type).
//
// What this does:
//   * Opens https://muse.ai/ in a normal WebView2 window. The user signs in
//     on Muse's own page, exactly as in a browser. No tokens are extracted,
//     stored, or reused by this app.
//   * Injects the Muse Folders script (injected/content.js + content.css,
//     ported from the Chrome extension v0.4) into the page so side chats can
//     be grouped into folders. Folder data stays inside the WebView's
//     localStorage on this PC only.
//
// What this does NOT do:
//   * Call any internal/undocumented Muse API.
//   * Automate or scrape muse.ai in the background.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder};

const CONTENT_JS: &str = include_str!("../../injected/content.js");
const CONTENT_CSS: &str = include_str!("../../injected/content.css");

/// Build the script that runs before the page's own scripts on every load:
/// 1. a chrome.storage.local -> localStorage shim (the folder script was
///    written for the Chrome extension),
/// 2. the folder CSS as a <style> element,
/// 3. the folder script itself, unchanged.
fn injection_script() -> String {
    let mut s = String::new();
    s.push_str(
        r#"
(() => {
  if (window.__museFoldersTauri) return;
  window.__museFoldersTauri = true;

  // --- chrome.storage.local shim backed by localStorage ---
  try {
    window.chrome = window.chrome || {};
    if (!window.chrome.storage || !window.chrome.storage.local) {
      const local = {
        get(key, cb) {
          let out = {};
          try {
            const raw = localStorage.getItem(key);
            if (raw != null) out = { [key]: JSON.parse(raw) };
          } catch (e) { /* start empty */ }
          if (cb) cb(out);
        },
        set(obj, cb) {
          try {
            for (const k of Object.keys(obj)) {
              localStorage.setItem(k, JSON.stringify(obj[k]));
            }
          } catch (e) { /* storage full/blocked: ignore */ }
          if (cb) cb();
        },
      };
      window.chrome.storage = { local };
    }
  } catch (e) { /* shim failed: folder script will no-op safely */ }

  // --- folder CSS ---
  const cssText = "#,
    );
    s.push_str(&serde_json::to_string(CONTENT_CSS).unwrap_or_else(|_| "\"\"".to_string()));
    s.push_str(
        r#";
  const addCss = () => {
    if (document.getElementById('mf-tauri-style')) return;
    const st = document.createElement('style');
    st.id = 'mf-tauri-style';
    st.textContent = cssText;
    (document.head || document.documentElement).appendChild(st);
  };
  if (document.head) addCss();
  else document.addEventListener('DOMContentLoaded', addCss, { once: true });
})();
"#,
    );
    // The folder script is appended as its own script run, after the shim.
    // It is an IIFE, so it can simply follow in the same initialization script.
    s.push_str("\n;\n");
    s.push_str(CONTENT_JS);
    s
}

/// Startup update check (Tauri updater plugin).
/// Looks at the GitHub Releases `latest.json` of Peragami/muse-tauri-client
/// (endpoint + pubkey are in tauri.conf.json). If a newer signed release is
/// published, it is downloaded, installed, and the app restarts itself.
/// Any failure (offline, no release yet, bad signature) is ignored silently:
/// the app simply starts as-is.
async fn check_for_update(app: tauri::AppHandle) {
    use tauri_plugin_updater::UpdaterExt;
    let updater = match app.updater() {
        Ok(u) => u,
        Err(_) => return,
    };
    if let Ok(Some(update)) = updater.check().await {
        if update
            .download_and_install(|_chunk, _total| {}, || {})
            .await
            .is_ok()
        {
            app.restart();
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let url: tauri::Url = "https://muse.ai/"
                .parse()
                .expect("hard-coded muse.ai URL must parse");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .devtools(true)
                .title("Muse")
                .inner_size(1280.0, 860.0)
                .min_inner_size(900.0, 600.0)
                .initialization_script(&injection_script())
                .build()?;
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                check_for_update(handle).await;
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Muse Tauri");
}

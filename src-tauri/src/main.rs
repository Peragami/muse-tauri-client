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

  // --- chrome.storage.local shim: localStorage cache + save file ---
  // The folder state is persisted by the app to `muse-folders.json` next
  // to the executable (Rust commands folders_load / folders_save, exposed
  // to this page only on muse.ai via the remote-muse capability).
  // localStorage mirrors the same data as a cache and as a fallback when
  // IPC or the file is unavailable (e.g. a read-only install folder).
  try {
    window.chrome = window.chrome || {};
    if (!window.chrome.storage || !window.chrome.storage.local) {
      const STORE_KEY = 'museFolders.v1'; // same key the folder script uses
      let invokeFn = null;
      let readyResolve;
      const ready = new Promise((r) => { readyResolve = r; });
      let saveTimer = null;
      const lsGet = () => { try { return localStorage.getItem(STORE_KEY); } catch (e) { return null; } };
      const queueSave = () => {
        if (!invokeFn) return;
        clearTimeout(saveTimer);
        saveTimer = setTimeout(() => {
          const raw = lsGet();
          if (raw == null) return;
          let pretty = raw;
          try { pretty = JSON.stringify(JSON.parse(raw), null, 2); } catch (e) { /* keep raw */ }
          invokeFn('folders_save', { data: pretty }).catch(() => {});
        }, 300);
      };
      (async () => {
        // The Tauri IPC bridge may appear slightly after this script runs.
        const deadline = Date.now() + 2000;
        while (Date.now() < deadline) {
          const core = window.__TAURI__ && window.__TAURI__.core;
          if (core && core.invoke) { invokeFn = core.invoke.bind(core); break; }
          await new Promise((r) => setTimeout(r, 100));
        }
        if (invokeFn) {
          try {
            const fileData = await invokeFn('folders_load');
            if (fileData) {
              try { JSON.parse(fileData); localStorage.setItem(STORE_KEY, fileData); } catch (e) { /* bad file: keep cache */ }
            } else if (lsGet() != null) {
              queueSave(); // first run on this version: migrate cache into the file
            }
          } catch (e) { /* file IO unavailable: localStorage only */ }
        }
        readyResolve();
      })();
      const local = {
        get(key, cb) {
          ready.then(() => {
            let out = {};
            try {
              const raw = localStorage.getItem(key);
              if (raw != null) out = { [key]: JSON.parse(raw) };
            } catch (e) { /* start empty */ }
            if (cb) cb(out);
          });
        },
        set(obj, cb) {
          try {
            for (const k of Object.keys(obj)) {
              localStorage.setItem(k, JSON.stringify(obj[k]));
            }
          } catch (e) { /* storage full/blocked: ignore */ }
          queueSave();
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

  // --- title bar theme sync: follow the page's light/dark theme ---
  let mfTheme = null;
  const syncTheme = () => {
    try {
      let dark = null;
      const scheme = getComputedStyle(document.documentElement).colorScheme || '';
      if (scheme.includes('dark') && !scheme.includes('light')) dark = true;
      else if (scheme.includes('light') && !scheme.includes('dark')) dark = false;
      if (dark === null && document.body) {
        const bg = getComputedStyle(document.body).backgroundColor || '';
        const mm = bg.match(/[\d.]+/g);
        if (mm && mm.length >= 3) {
          dark = (0.2126 * +mm[0] + 0.7152 * +mm[1] + 0.0722 * +mm[2]) < 128;
        }
      }
      if (dark === null) dark = !!(window.matchMedia && matchMedia('(prefers-color-scheme: dark)').matches);
      const theme = dark ? 'dark' : 'light';
      if (theme !== mfTheme) {
        const w = window.__TAURI__ && window.__TAURI__.window;
        if (w) {
          mfTheme = theme;
          w.getCurrentWindow().setTheme(theme).catch(() => { mfTheme = null; });
        }
      }
    } catch (e) { /* ignore */ }
  };
  setInterval(syncTheme, 1500);
  new MutationObserver(syncTheme).observe(document.documentElement, {
    attributes: true, attributeFilter: ['class', 'style', 'data-theme'],
  });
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

/// Path of the folder save file: `muse-folders.json` next to the exe.
fn save_file_path() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join("muse-folders.json"))
}

/// Called from the injected shim (muse.ai page, main window only):
/// returns the save file contents, or None when there is no file yet.
#[tauri::command]
fn folders_load() -> Option<String> {
    let path = save_file_path()?;
    std::fs::read_to_string(path)
        .ok()
        .filter(|s| !s.trim().is_empty())
}

/// Called from the injected shim whenever the folder state changes:
/// writes the save file (via a temp file + rename, so a crash mid-write
/// cannot corrupt the previous save).
#[tauri::command]
fn folders_save(data: String) -> Result<(), String> {
    let path = save_file_path().ok_or_else(|| "exe path unknown".to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![folders_load, folders_save])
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

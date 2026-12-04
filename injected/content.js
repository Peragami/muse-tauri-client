// Muse Folders v0.4 (Tauri build) — unofficial personal client.
// Storage: in the Tauri build, chrome.storage.local is shimmed to localStorage
// by the injection script in src-tauri/src/main.rs before this file runs.
// Targets the real muse.ai sidebar structure (verified 2026-12-04):
//   <section> <div class="group/nav-section">…<span>サイドチャット</span>…</div>
//   <div id="<aria-controls target>"> …chat rows… </div> </section>
// All state lives in chrome.storage.local.
(() => {
  'use strict';

  const STORE_KEY = 'museFolders.v1';
  let state = { folders: [], assign: {}, collapsed: {} };
  let container = null;
  let applying = false;
  let observer = null;
  let scheduled = false;

  const uid = () => 'f' + Math.random().toString(36).slice(2, 9);
  const save = () => chrome.storage.local.set({ [STORE_KEY]: state });

  chrome.storage.local.get(STORE_KEY, (res) => {
    if (res && res[STORE_KEY]) state = res[STORE_KEY];
    boot();
  });

  // ---------- detection ----------
  function findSection() {
    const spans = document.querySelectorAll('span');
    for (const s of spans) {
      if (s.children.length === 0 && s.textContent.trim() === 'サイドチャット') {
        const sec = s.closest('section');
        if (sec) return sec;
      }
    }
    return null;
  }

  function findContainer() {
    const sec = findSection();
    if (!sec) return null;
    const btn = sec.querySelector('button[aria-controls]');
    if (btn) {
      const target = document.getElementById(btn.getAttribute('aria-controls'));
      if (target) return target;
    }
    // fallback: the section child with the most element children (besides header)
    let best = null, bestCount = 0;
    [...sec.children].forEach((c) => {
      if (c.classList && c.classList.contains('group/nav-section')) return;
      const n = c.querySelectorAll('*').length;
      if (n > bestCount) { bestCount = n; best = c; }
    });
    return best;
  }

  function getRows() {
    if (!container) return [];
    let rows = [...container.children].filter((e) => !e.classList.contains('mf-injected'));
    // descend one level if the container wraps a single list element
    if (rows.length === 1 && rows[0].children.length >= 3) {
      container = rows[0];
      rows = [...container.children].filter((e) => !e.classList.contains('mf-injected'));
    }
    return rows.filter((e) => (e.textContent || '').trim().length > 0);
  }

  function titleOf(row) {
    let t = (row.textContent || '').trim().replace(/\s+/g, ' ');
    t = t.replace(/\d{1,2}月\d{1,2}日.*$/, '').replace(/\d+\s*(時間|分|秒)前.*$/, '').replace(/\d{1,2}:\d{2}.*$/, '').trim();
    return t.slice(0, 60);
  }
  function chatKeyOf(row) {
    const a = row.matches('a') ? row : row.querySelector('a[href]');
    if (a && a.getAttribute('href')) return 'href:' + a.getAttribute('href');
    return 'title:' + titleOf(row);
  }

  // ---------- UI ----------
  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    e.classList.add('mf-injected');
    return e;
  }

  function createFolder() {
    const name = prompt('フォルダ名を入力してください');
    if (!name || !name.trim()) return;
    state.folders.unshift({ id: uid(), name: name.trim() }); // newest folder on top
    save(); applyLayout();
  }

  function buildToolbar() {
    const bar = el('div', 'mf-toolbar');
    const title = el('span', 'mf-toolbar-title', '📁 フォルダ');
    title.classList.remove('mf-injected');
    const addBtn = el('button', 'mf-btn mf-add-btn', '＋ 新規');
    addBtn.addEventListener('click', createFolder);
    bar.append(title, addBtn);
    return bar;
  }

  // VS Code-style header action: a folder+ icon button placed immediately
  // left of the section's own + (new chat) button in the header row.
  const FOLDER_PLUS_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 11v6M9 14h6"/></svg>';

  function ensureHeaderButton() {
    const sec = findSection();
    if (!sec) return false;
    if (sec.querySelector('.mf-header-add')) return true;
    const span = [...sec.querySelectorAll('span')].find(
      (s) => s.children.length === 0 && s.textContent.trim() === 'サイドチャット'
    );
    if (!span) return false;
    const h3 = span.closest('h3');
    const header = h3 ? h3.parentElement : null;
    if (!header) return false;
    const headingBtn = header.querySelector('button[aria-controls]');
    let target = [...header.querySelectorAll('button')].find(
      (b) => b !== headingBtn && !b.classList.contains('mf-header-add')
    );
    if (!target) {
      // fallback: any button in the section that is outside the chat list
      target = [...sec.querySelectorAll('button')].find(
        (b) => b !== headingBtn && !b.classList.contains('mf-header-add') && !(container && container.contains(b))
      );
    }
    if (!target || !target.parentElement) return false;
    const btn = document.createElement('button');
    btn.className = 'mf-header-add mf-injected';
    btn.type = 'button';
    btn.title = 'フォルダを作成';
    btn.setAttribute('aria-label', 'フォルダを作成');
    btn.innerHTML = FOLDER_PLUS_SVG;
    btn.addEventListener('click', (ev) => {
      ev.preventDefault(); ev.stopPropagation(); createFolder();
    });
    target.parentElement.insertBefore(btn, target);
    return true;
  }

  function folderHeader(folder) {
    const h = el('div', 'mf-folder-header');
    const isClosed = !!state.collapsed[folder.id];
    const toggle = el('span', 'mf-toggle', isClosed ? '▸' : '▾');
    toggle.classList.remove('mf-injected');
    const name = el('span', 'mf-folder-name', folder.name);
    name.classList.remove('mf-injected');
    const menuBtn = el('button', 'mf-mini-btn', '⋯');
    menuBtn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const act = prompt(`フォルダ「${folder.name}」\n1: 名前を変更  2: フォルダを削除（チャットは未分類に戻ります）`, '1');
      if (act === '1') {
        const n = prompt('新しいフォルダ名', folder.name);
        if (n && n.trim()) { folder.name = n.trim(); save(); applyLayout(); }
      } else if (act === '2') {
        state.folders = state.folders.filter((f) => f.id !== folder.id);
        Object.keys(state.assign).forEach((k) => { if (state.assign[k] === folder.id) delete state.assign[k]; });
        save(); applyLayout();
      }
    });
    h.addEventListener('click', () => {
      state.collapsed[folder.id] = !state.collapsed[folder.id];
      save(); applyLayout();
    });
    h.append(toggle, name, menuBtn);
    return h;
  }

  // One shared overlay button, positioned with position:fixed next to the
  // hovered row — appending into the row itself landed in odd places because
  // the app's row wrappers are taller than the visible row.
  let overlayBtn = null;
  let hoverRow = null;
  let hideTimer = null;

  function ensureOverlay() {
    if (overlayBtn) return overlayBtn;
    const btn = document.createElement('button');
    btn.className = 'mf-assign-overlay';
    btn.textContent = '📁';
    btn.title = 'フォルダへ移動';
    btn.style.display = 'none';
    btn.addEventListener('mouseenter', () => clearTimeout(hideTimer));
    btn.addEventListener('mouseleave', scheduleHide);
    btn.addEventListener('click', (ev) => {
      ev.preventDefault(); ev.stopPropagation();
      if (!hoverRow) return;
      const row = hoverRow;
      if (!state.folders.length) { alert('先にフォルダを作成してください'); return; }
      const list = state.folders.map((f, i) => `${i + 1}: ${f.name}`).join('\n');
      const ans = prompt(`「${titleOf(row)}」の移動先フォルダ番号（0: 未分類に戻す）\n${list}`, '0');
      if (ans == null) return;
      const n = parseInt(ans, 10);
      const key = chatKeyOf(row);
      if (n === 0) delete state.assign[key];
      else if (state.folders[n - 1]) state.assign[key] = state.folders[n - 1].id;
      save(); applyLayout();
    });
    document.body.appendChild(btn);
    overlayBtn = btn;
    return btn;
  }
  function scheduleHide() {
    hideTimer = setTimeout(() => { if (overlayBtn) overlayBtn.style.display = 'none'; }, 250);
  }
  function attachAssignButton(row) {
    if (row.dataset.mfHover) return;
    row.dataset.mfHover = '1';
    row.addEventListener('mouseenter', () => {
      clearTimeout(hideTimer);
      hoverRow = row;
      const btn = ensureOverlay();
      const r = row.getBoundingClientRect();
      btn.style.top = (r.top + r.height / 2) + 'px';
      btn.style.left = (r.right - 72) + 'px'; // leave room for the app's own … menu
      btn.style.display = 'block';
    });
    row.addEventListener('mouseleave', scheduleHide);
  }

  // ---------- layout ----------
  function applyLayout() {
    if (!container || applying) return;
    const rows = getRows();
    if (!rows.length) return;
    applying = true;
    try {
      rows.forEach((r) => attachAssignButton(r));
      container.querySelectorAll(':scope > .mf-injected').forEach((n) => n.remove());

      const byFolder = new Map(state.folders.map((f) => [f.id, []]));
      const loose = [];
      rows.forEach((r) => {
        const fid = state.assign[chatKeyOf(r)];
        if (fid && byFolder.has(fid)) byFolder.get(fid).push(r); else loose.push(r);
      });

      // The toolbar is only a fallback: once the VS Code-style header
      // button is in place, the bar itself is not rendered at all.
      const order = ensureHeaderButton() ? [...loose] : [buildToolbar(), ...loose];
      state.folders.forEach((f) => {
        order.push(folderHeader(f));
        if (!state.collapsed[f.id]) order.push(...byFolder.get(f.id));
      });
      const inOrder = new Set(order.filter((n) => !n.classList.contains('mf-injected')));
      rows.forEach((r) => { r.style.display = inOrder.has(r) ? '' : 'none'; });
      order.forEach((n) => container.appendChild(n));
    } finally {
      applying = false;
    }
  }


  // ---------- Chrome promo hider (Tauri build only) ----------
  // The "Muse for Chrome" promo card is meaningless inside the Tauri app
  // (it is not Chrome), so hide the card whenever it appears. The shim in
  // main.rs sets window.__museFoldersTauri before this script runs; in the
  // Chrome extension this stays inactive.
  function hideChromePromo() {
    if (!window.__museFoldersTauri) return;
    const NEEDLE = 'Google Chrome拡張機能を入手';
    const all = document.querySelectorAll('div,section,aside');
    for (const el of all) {
      const t = el.textContent || '';
      if (!t.includes(NEEDLE)) continue;
      // smallest container that still holds the promo text
      if ([...el.children].some((c) => (c.textContent || '').includes(NEEDLE))) continue;
      let card = el;
      for (let i = 0; i < 6 && card.parentElement; i++) {
        const p = card.parentElement;
        if (!(p.textContent || '').includes(NEEDLE)) break;
        const r = p.getBoundingClientRect();
        if (r.width > 640 || r.height > 640) break;
        card = p;
      }
      if (card.style.display !== 'none') {
        card.style.display = 'none';
        console.log('[MuseFolders] hid Chrome promo card');
      }
    }
  }

  function scheduleRefresh() {
    if (scheduled) return;
    scheduled = true;
    setTimeout(() => {
      scheduled = false;
      hideChromePromo();
      const c = findContainer();
      if (c) { container = c; applyLayout(); }
    }, 400);
  }

  function boot() {
    const tryFind = () => {
      const c = findContainer();
      if (c) {
        container = c;
        applyLayout();
        observer = new MutationObserver(scheduleRefresh);
        observer.observe(document.body, { childList: true, subtree: true });
        console.log('[MuseFolders] v0.4-tauri active, rows:', getRows().length);
      } else {
        setTimeout(tryFind, 1500);
      }
    };
    tryFind();
  }
})();

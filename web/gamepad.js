// Globals imported by the wasm module: Gamepad API (buttons/sticks), DualShock/DualSense/Xbox vibration,
// and the MUGEN .zip import button (packs persisted in IndexedDB).
(function () {
  const K = { U: 1, D: 2, L: 4, R: 8, a: 16, b: 32, c: 64, x: 128, y: 256, z: 512, s: 1024, d: 2048, w: 4096, t: 16384, s1: 524288, s2: 1048576, s3: 2097152, s4: 4194304 };
  const held = new Map();
  // False while the page is blurred: pads keep reporting their last state (some browsers stop polling them
  // altogether), so a button held at that moment would stay pressed for the rest of the session.
  let pageActive = true;
  const cursor = { x: 0, y: 0 };
  const keepCursor = (e) => { cursor.x = e.clientX; cursor.y = e.clientY; };
  window.addEventListener('pointermove', keepCursor, true);
  window.addEventListener('pointerdown', keepCursor, true);
  function pointerUp(source = cursor) {
    const init = { bubbles: true, cancelable: true, button: 0, buttons: 0, pointerId: source.pointerId ?? 1, pointerType: source.pointerType ?? 'mouse', isPrimary: source.isPrimary ?? true, clientX: source.clientX ?? cursor.x, clientY: source.clientY ?? cursor.y };
    const e = typeof PointerEvent === 'function' ? new PointerEvent('pointerup', init) : new MouseEvent('pointerup', init);
    if (e.pointerType === undefined) Object.defineProperty(e, 'pointerType', { value: init.pointerType });
    if (e.pointerId === undefined) Object.defineProperty(e, 'pointerId', { value: init.pointerId });
    return e;
  }
  function releaseAll() {
    const c = document.getElementById('glcanvas');
    if (!c) return;
    for (const [code, e] of held) c.dispatchEvent(new KeyboardEvent('keyup', { code, key: e.key, keyCode: e.keyCode, bubbles: true }));
    held.clear();
    try { c.dispatchEvent(new MouseEvent('mouseup', { button: 0, buttons: 0, bubbles: true })); } catch (e) {}
    try { c.dispatchEvent(pointerUp()); } catch (e) {}
  }
  window.addEventListener('keydown', (e) => { if (e.code) held.set(e.code, { key: e.key, keyCode: e.keyCode }); }, true);
  window.addEventListener('keyup', (e) => { held.delete(e.code); }, true);
  window.addEventListener('blur', () => { pageActive = false; releaseAll(); });
  window.addEventListener('focus', () => { pageActive = true; });
  window.addEventListener('pagehide', releaseAll);
  window.addEventListener('contextmenu', releaseAll);
  document.addEventListener('visibilitychange', () => { if (document.hidden) releaseAll(); });
  function pads() {
    if (!navigator.getGamepads) return [];
    try {
      return Array.from(navigator.getGamepads()).filter((p) => p && p.connected);
    } catch (error) {
      if (error.name !== 'SecurityError') throw error;
      return [];
    }
  }
  function padBits(ax, ay, pr) {
    let b = 0;
    if (ay < -0.5 || pr(12)) b |= K.U; if (ay > 0.5 || pr(13)) b |= K.D; if (ax < -0.5 || pr(14)) b |= K.L; if (ax > 0.5 || pr(15)) b |= K.R;
    if (pr(2)) b |= K.x; if (pr(3)) b |= K.y; if (pr(0)) b |= K.a; if (pr(1)) b |= K.b;
    if (pr(4)) b |= K.s1; if (pr(6)) b |= K.s2; if (pr(5)) b |= K.s3; if (pr(7)) b |= K.s4;
    const start = pr(9), select = pr(8);
    if (start && select) b |= K.d | K.w; else if (start) b |= K.d; else if (select) b |= K.t;
    if (pr(10) && pr(11)) b |= K.t; else if (pr(11)) b |= K.s;
    return b;
  }
  function state(i) {
    const p = pads()[i]; if (!p || !pageActive || document.hidden) return 0;
    const pr = (n) => !!(p.buttons[n] && p.buttons[n].pressed);
    return padBits(p.axes[0] || 0, p.axes[1] || 0, pr);
  }
  async function rumble(i, strong, weak, ms) {
    const p = pads()[i]; if (!p) return;
    const a = p.vibrationActuator || (p.hapticActuators && p.hapticActuators[0]);
    try {
      if (a && a.playEffect) await a.playEffect(a.type || 'dual-rumble', { duration: ms, strongMagnitude: strong, weakMagnitude: weak });
      else if (a && a.pulse) await a.pulse(Math.max(strong, weak), ms);
    } catch {}
  }
  window.__gamepad = { state, padBits };
  window.ume_gp_count = () => pads().length;
  window.ume_gp_state = (i) => state(i);
  window.ume_gp_name = (i) => { const p = pads()[i]; return p ? p.id : ''; };
  window.ume_gp_rumble = (i, s, w, ms) => { void rumble(i, s, w, ms); };
  window.ume_set_import_rect = (x, y, w, h) => {
    const b = document.getElementById('imp'), c = document.getElementById('glcanvas');
    if (!b || !c) return;
    if (w <= 0) { b.style.display = 'none'; return; }
    const r = c.getBoundingClientRect();
    const scaleX = r.width / c.width, scaleY = r.height / c.height;
    Object.assign(b.style, { display: 'block', left: (r.left + x * scaleX) + 'px', top: (r.top + y * scaleY) + 'px', width: (w * scaleX) + 'px', height: (h * scaleY) + 'px' });
  };
  window.ume_storage_get = (k) => { try { return localStorage.getItem('ume.' + k) || ''; } catch (e) { return ''; } };
  window.ume_storage_set = (k, v) => { try { localStorage.setItem('ume.' + k, v); } catch (e) {} };
  window.ume_dpr = () => window.devicePixelRatio || 1;

  let insets = null;
  const readInsets = () => {
    const probe = document.createElement('div');
    probe.style.cssText = 'position:fixed;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)';
    document.body.appendChild(probe);
    const cs = getComputedStyle(probe);
    insets = [cs.paddingTop, cs.paddingRight, cs.paddingBottom, cs.paddingLeft].map((v) => parseFloat(v) || 0);
    probe.remove();
  };
  const invalidateInsets = () => { insets = null; };
  window.addEventListener('resize', invalidateInsets);
  window.visualViewport?.addEventListener('resize', invalidateInsets);
  window.addEventListener('pageshow', invalidateInsets);
  window.ume_safe_inset = (i) => { if (!insets) readInsets(); return insets[i]; };

  window.umeStartImports = function (wasm) {
    const DB = 'ultimate-mugen', ST = 'packs';
    function db() { return new Promise((res, rej) => { const r = indexedDB.open(DB, 1); r.onupgradeneeded = () => r.result.createObjectStore(ST); r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); }); }
    async function digest(buf) {
      try { const h = await crypto.subtle.digest('SHA-256', buf); return Array.from(new Uint8Array(h), (x) => x.toString(16).padStart(2, '0')).join(''); }
      catch (e) { let h = 2166136261; for (let i = 0; i < buf.length; i++) { h ^= buf[i]; h = Math.imul(h, 16777619) >>> 0; } return 'f' + buf.length + '-' + h.toString(16); }
    }
    const seen = new Set();
    // A write counts only once its transaction commits; a full quota must not pass for a saved pack.
    async function write(op, label) {
      try {
        const d = await db();
        try { await new Promise((res, rej) => { const t = d.transaction(ST, 'readwrite'); op(t.objectStore(ST)); t.oncomplete = res; t.onerror = t.onabort = () => rej(t.error); }); } finally { d.close(); }
        return true;
      } catch (e) { console.warn('[import] ' + label + ' failed: ' + ((e && e.name) || e)); return false; }
    }
    const store = (key, buf) => write((s) => s.put(buf, key), 'saving pack ' + key);
    async function keys() { try { const d = await db(); return await new Promise((res) => { const rq = d.transaction(ST).objectStore(ST).getAllKeys(); rq.onsuccess = () => res(rq.result || []); rq.onerror = () => res([]); }); } catch (e) { return []; } }
    async function get(key) { try { const d = await db(); return await new Promise((res) => { const rq = d.transaction(ST).objectStore(ST).get(key); rq.onsuccess = () => res(rq.result); rq.onerror = () => res(null); }); } catch (e) { return null; } }
    const remove = (key) => write((s) => s.delete(key), 'removing pack ' + key);
    async function importSlot() { while (wasm.ume_import_pending() >= 2) await new Promise((r) => setTimeout(r, 40)); }
    async function accept(buf, knownId) {
      const id = knownId || await digest(buf);
      if (seen.has(id)) return false;
      seen.add(id);
      if (!wasm.ume_import(buf, id)) { seen.delete(id); return false; }
      await importSlot();
      return id;
    }
    async function send(file, kept) { const buf = new Uint8Array(await file.arrayBuffer()); const id = await accept(buf); if (id) { kept.push(id); await store(id, buf); } }
    async function settle(epoch, kept) {
      for (let waited = 0; waited < 300000 && !wasm.ume_import_settled(); waited += 250) await new Promise((r) => setTimeout(r, 250));
      if (wasm.ume_import_cancels() === epoch) return;
      for (const id of kept) if (!wasm.ume_import_done(id)) { seen.delete(id); await remove(id); }
    }
    window.umeImport = (files) => {
      files = Array.from(files).filter((file) => /\.zip$/i.test(file.name));
      if (!files.length) return;
      wasm.ume_import_begin();
      // One unreadable file (moved or deleted after picking) must not drop the rest of the batch.
      const epoch = wasm.ume_import_cancels(), kept = [];
      (async () => {
        try {
          for (const f of files) {
            if (wasm.ume_import_cancels() !== epoch) break;
            try { await send(f, kept); } catch (e) { console.warn('[import] skipped ' + f.name + ': ' + (e && e.message)); }
          }
        } finally { wasm.ume_import_end(); }
        await settle(epoch, kept);
      })();
    };
    window.umeClearImports = async () => { seen.clear(); await write((s) => s.clear(), 'clearing packs'); };
    (async () => {
      const ks = await keys();
      wasm.ume_import_begin();
      try {
        for (const key of ks) {
          const value = await get(key);
          if (!value) continue;
          const buf = new Uint8Array(value);
          // The IndexedDB key is the content digest, so the bootstrap does not hash every pack again.
          const id = await accept(buf, key);
          if (id && key !== id && await store(id, buf)) await remove(key);
        }
      } finally { wasm.ume_import_end(); }
    })();
    const input = document.getElementById('ume-file');
    if (input) input.addEventListener('change', () => { window.umeImport(input.files); input.value = ''; });
    const imp = document.getElementById('imp');
    window.addEventListener('keydown', (e) => { if (e.key === 'Enter' && !e.repeat && !e.defaultPrevented && e.target !== input && imp && imp.style.display === 'block' && input) input.click(); });
    window.addEventListener('dragover', (e) => e.preventDefault());
    window.addEventListener('drop', (e) => { e.preventDefault(); window.umeImport(e.dataTransfer.files); });
  };
})();

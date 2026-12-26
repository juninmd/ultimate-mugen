(() => {
  const TEXTS = {
    en: { install: 'Install the game', hint: 'Plays offline the fighters and stages you already opened', close: 'Close' },
    pt: { install: 'Instalar o jogo', hint: 'Joga offline com os lutadores e cenários que você já abriu', close: 'Fechar' },
    es: { install: 'Instalar el juego', hint: 'Juega sin conexión con los luchadores y escenarios que ya abriste', close: 'Cerrar' },
  };
  const DISMISSED = 'ume-install-dismissed';
  const VISIBLE_MS = 15000;
  const tx = TEXTS[(navigator.language || 'en').slice(0, 2)] || TEXTS.en;
  const standalone = () => matchMedia('(display-mode: standalone), (display-mode: fullscreen)').matches || navigator.standalone === true;
  const dismissed = () => { try { return localStorage.getItem(DISMISSED) === '1'; } catch (e) { return false; } };
  let deferred = null;
  let pill = null;
  let timer = 0;

  const hide = () => { clearTimeout(timer); if (pill) pill.remove(); pill = null; };
  const dismiss = () => { hide(); try { localStorage.setItem(DISMISSED, '1'); } catch (e) {} };

  const show = () => {
    if (pill || !deferred || standalone() || dismissed()) return;
    pill = document.createElement('div');
    pill.id = 'install';
    pill.setAttribute('role', 'dialog');
    pill.setAttribute('aria-label', tx.install);
    pill.style.cssText = 'position:fixed;right:calc(env(safe-area-inset-right) + 12px);bottom:calc(env(safe-area-inset-bottom) + 12px);z-index:9;display:flex;align-items:center;gap:10px;max-width:min(420px,calc(100% - 24px));padding:8px 8px 8px 14px;border-radius:12px;background:rgba(11,7,22,.9);color:#e9e4ff;font:600 13px system-ui,sans-serif;box-shadow:0 4px 18px rgba(0,0,0,.45)';
    const text = document.createElement('span');
    text.textContent = tx.hint;
    const go = document.createElement('button');
    go.type = 'button';
    go.textContent = tx.install;
    go.style.cssText = 'border:0;border-radius:8px;padding:8px 14px;background:#22e8ff;color:#0b0716;font:700 13px system-ui,sans-serif;cursor:pointer;white-space:nowrap';
    const close = document.createElement('button');
    close.type = 'button';
    close.textContent = '×';
    close.setAttribute('aria-label', tx.close);
    close.style.cssText = 'border:0;background:none;color:#e9e4ff;font:700 18px system-ui,sans-serif;padding:2px 6px;cursor:pointer';
    go.addEventListener('click', async () => {
      const prompt = deferred;
      deferred = null;
      hide();
      if (!prompt) return;
      prompt.prompt();
      const choice = await prompt.userChoice.catch(() => null);
      if (choice && choice.outcome === 'dismissed') dismiss();
    });
    close.addEventListener('click', dismiss);
    pill.append(text, go, close);
    document.body.appendChild(pill);
    timer = setTimeout(hide, VISIBLE_MS);
  };

  window.addEventListener('beforeinstallprompt', (e) => {
    e.preventDefault();
    deferred = e;
    show();
  });
  window.addEventListener('appinstalled', () => { deferred = null; hide(); });
  window.umeInstall = { show, hide, available: () => !!deferred };
})();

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

  const removeNow = (node) => {
    if (node && node.parentNode) node.remove();
  };

  const hide = () => {
    clearTimeout(timer);
    if (!pill) return;
    const node = pill;
    pill = null;
    node.classList.remove('on');
    const animations = node.getAnimations ? node.getAnimations() : [];
    if (!animations.length) {
      removeNow(node);
      return;
    }
    const fallback = setTimeout(() => removeNow(node), 320);
    node.addEventListener('transitionend', () => {
      clearTimeout(fallback);
      removeNow(node);
    }, { once: true });
  };

  const dismiss = () => { hide(); try { localStorage.setItem(DISMISSED, '1'); } catch (e) {} };

  const show = () => {
    if (pill || !deferred || standalone() || dismissed()) return;
    pill = document.createElement('div');
    pill.id = 'install';
    pill.setAttribute('role', 'dialog');
    pill.setAttribute('aria-label', tx.install);
    const text = document.createElement('span');
    text.textContent = tx.hint;
    const go = document.createElement('button');
    go.type = 'button';
    go.className = 'ume-install-go';
    go.textContent = tx.install;
    const close = document.createElement('button');
    close.type = 'button';
    close.className = 'ume-install-close';
    close.textContent = '×';
    close.setAttribute('aria-label', tx.close);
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
    requestAnimationFrame(() => { if (pill) pill.classList.add('on'); });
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

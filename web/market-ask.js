(function () {
  const STYLE = `
    #market-ask { width: min(560px, calc(100vw - 32px)); box-sizing: border-box; padding: 20px; border: 1px solid #b388ff; border-radius: 14px; background: #170d2b; color: #e9e4ff; font: 15px/1.45 system-ui, sans-serif; }
    #market-ask::backdrop { background: rgba(0, 0, 0, .7); }
    #market-ask h2 { margin: 0 0 10px; color: #ffcc33; font-size: 19px; overflow-wrap: anywhere; }
    #market-ask p { margin: 0 0 8px; color: #c9c3dd; }
    #market-ask input { width: 100%; box-sizing: border-box; margin: 8px 0 12px; padding: 12px; border: 1px solid #6b5f8f; border-radius: 8px; background: #0b0716; color: #fff; font: 16px system-ui, sans-serif; }
    #market-ask a { color: #22e8ff; }
    #market-ask div { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 8px; }
    #market-ask button { min-height: 44px; padding: 0 16px; border: 0; border-radius: 8px; background: #3a2c5e; color: #fff; font: 600 15px system-ui, sans-serif; cursor: pointer; }
    #market-ask button.save { background: #1f8f4e; }
    #market-ask button.remove { background: #b3324a; margin-right: auto; }
    #market-ask :focus-visible { outline: 2px solid #22e8ff; outline-offset: 2px; }`;
  let wasm = null;

  function element(tag, props, children = []) {
    const node = Object.assign(document.createElement(tag), props);
    node.append(...children);
    return node;
  }

  function show(form) {
    document.getElementById('market-ask')?.remove();
    const input = element('input', { type: form.secret ? 'password' : 'text', autocomplete: 'off', spellcheck: false, maxLength: 300 });
    input.setAttribute('autocapitalize', 'none');
    input.setAttribute('aria-labelledby', 'market-ask-title');
    const close = () => {
      input.value = '';
      dialog.remove();
      document.getElementById('glcanvas')?.focus();
    };
    const answer = (value) => {
      wasm?.ume_market_answer(form.code, value);
      close();
    };
    const submit = () => {
      const value = input.value.trim();
      if (value) answer(value);
      else input.focus();
    };
    const button = (label, className, run) => {
      const node = element('button', { type: 'button', textContent: label, className });
      node.addEventListener('click', run);
      return node;
    };
    const actions = [button(form.cancel, 'cancel', close), button(form.save, 'save', submit)];
    if (form.remove) actions.unshift(button(form.remove, 'remove', () => answer(undefined)));
    const body = [
      element('style', { textContent: STYLE }),
      element('h2', { id: 'market-ask-title', textContent: form.title }),
      ...form.lines.map((text) => element('p', { textContent: text })),
    ];
    if (form.link && form.link.url.startsWith('https://github.com/')) {
      body.push(element('p', {}, [element('a', { href: form.link.url, target: '_blank', rel: 'noopener noreferrer', textContent: form.link.label })]));
    }
    const picks = form.suggestions.map((text) => button(text, 'pick', () => { input.value = text; input.focus(); }));
    const dialog = element('dialog', { id: 'market-ask' }, [...body, input, element('div', {}, picks), element('div', {}, actions)]);
    dialog.setAttribute('aria-labelledby', 'market-ask-title');
    dialog.addEventListener('cancel', (event) => { event.preventDefault(); close(); });
    dialog.addEventListener('keydown', (event) => {
      event.stopPropagation();
      if (event.key === 'Enter' && event.target === input) { event.preventDefault(); submit(); }
    });
    document.body.append(dialog);
    dialog.showModal();
    input.focus();
  }

  window.ume_market_ask = (json) => show(JSON.parse(json));
  window.umeStartMarketAsk = (module) => { wasm = module; };
})();

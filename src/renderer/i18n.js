// Interface languages. The pages stay in English; this layer swaps known text from lang/<code>.js.
// Text written by the user or by another app is marked with data-raw (or listed in RAW) and never touched.
(() => {
  const KEY = 'hd.lang';
  const norm = (s) => s.trim().replace(/\s+/g, ' ');
  const LOCALES = { en: '', tr: 'tr-TR', de: 'de-DE', es: 'es-ES', fr: 'fr-FR', ru: 'ru-RU' };
  const NUMBER = '([+-]?[\\d.,:]+(?: ?[KMGT]?B)?)';

  function translator(source) {
    const exact = new Map(), patterns = [];
    for (const line of source.split('\n')) {
      const cut = line.indexOf('|');
      if (cut < 1) continue;
      const attr = line[0] === '@';
      const from = norm(line.slice(attr ? 1 : 0, cut)), to = line.slice(cut + 1).trim();
      if (!/\{#?\}/.test(from)) { exact.set(from, to); continue; }
      const body = from.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/\{#\}/g, NUMBER).replace(/\{\}/g, '(.+?)');
      patterns.push({ re: new RegExp('^' + body + '$'), to, attr });
    }
    const memory = new Map();
    function find(text, attr) {
      if (exact.has(text)) return exact.get(text);
      if (text.length > 400) return null;
      for (const p of patterns) {
        if (p.attr && !attr) continue;
        const m = text.match(p.re);
        if (m) return p.to.replace(/\{(=?)(\d)\}/g, (_, same, i) => (!same && find(m[i], attr)) || m[i]);
      }
      if (!text.includes(' · ')) return null;
      const parts = text.split(' · '), next = parts.map((x) => find(x, attr) ?? x);
      return next.some((x, i) => x !== parts[i]) ? next.join(' · ') : null;
    }
    return (text, attr = true) => {
      if (typeof text !== 'string' || !/[A-Za-z]/.test(text)) return text;
      const key = norm(text), id = (attr ? '@' : '') + key;
      if (!memory.has(id)) {
        if (memory.size > 3000) memory.clear();
        memory.set(id, find(key, attr));
      }
      const found = memory.get(id);
      return found == null ? text : text.match(/^\s*/)[0] + found + text.match(/\s*$/)[0];
    };
  }

  if (typeof module !== 'undefined') { module.exports = { translator, LOCALES }; return; }

  let lang;
  try { lang = localStorage.getItem(KEY); } catch {}
  const system = navigator.language.slice(0, 2).toLowerCase();
  if (!Object.hasOwn(LOCALES, lang)) lang = Object.hasOwn(LOCALES, system) ? system : 'en';
  const follow = (st) => {
    const next = st && st.runtime && st.runtime.language;
    if (!Object.hasOwn(LOCALES, next) || next === lang) return;
    try { localStorage.setItem(KEY, next); if (localStorage.getItem(KEY) !== next) return; } catch { return; }
    location.reload();
  };
  if (window.hd) { hd.onState(follow); hd.getState().then(follow).catch(() => {}); }

  window.t = (s) => s;
  if (lang === 'en') return;

  // Runs while the head is read, so the dictionary is there before the page scripts.
  document.write(`<script src="lang/${lang}.js"></script>`);
  let find;
  const t = (window.t = (s, attr) => (find ??= translator(window.HD_TEXT || ''))(s, attr));
  document.documentElement.lang = lang;
  for (const name of ['toLocaleDateString', 'toLocaleTimeString', 'toLocaleString']) {
    const original = Date.prototype[name];
    Date.prototype[name] = function (locale, options) { return original.call(this, !locale || !locale.length || /^en-/.test(locale) ? LOCALES[lang] : locale, options); };
  }
  for (const name of ['alert', 'confirm']) {
    const original = window[name].bind(window);
    window[name] = (text) => original(t(String(text)));
  }

  const SKIP = 'script, style, textarea, code, pre, [contenteditable="true"], [data-raw]';
  const RAW = [
    '.tk-title', '.tk-cal .chips em', '.sh-name', '.ln-pick-nm', '.ln-nm', '.cmd .nm', '.nm .n', '.ln-link:not(.ln-plus) span', '.pt-name', '.pt-addr',
    '.sky-head b', '.wp-name', '.rc-meta b', '#rcPName', '.ht-row span', '#favorites button:not(.favorites-all) span', '#wxResults', '.op-st > div',
    '.mp-title', '.mp-artist', '#liveName', '#peekTitle', '#peekArtist', '#focusTrack', '.lyric-line:not(.plain)', '.lyric-neighbor',
    '#agProject', '#agFile', '#agPath', '#agCode', '#agSteps li > span', '#aiThreads button > span', '.aiMsg.user > div', '.hd-answer p', '#aiPartial:not(:has(.aiThinking))'
  ].join(', ');
  const ATTRS = ['title', 'placeholder', 'aria-label', 'data-label'];

  function text(node) {
    const p = node.parentElement;
    if (!p || p.closest(SKIP) || p.closest(RAW)) return;
    const next = t(node.data, false);
    if (next !== node.data) node.data = next;
  }
  function attrs(node) {
    if (node.closest('[data-raw]')) return;
    for (const k of ATTRS) {
      const v = node.getAttribute(k);
      if (!v) continue;
      const next = t(v);
      if (next !== v) node.setAttribute(k, next);
    }
  }
  function tree(root) {
    if (root.nodeType === 3) return text(root);
    if (root.nodeType !== 1) return;
    attrs(root);
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) (walk.currentNode.nodeType === 3 ? text : attrs)(walk.currentNode);
  }
  document.addEventListener('DOMContentLoaded', () => {
    tree(document.body);
    const watch = new MutationObserver((list) => {
      for (const m of list) {
        if (m.type === 'childList') for (const n of m.addedNodes) { if (n.isConnected) tree(n); }
        else if (m.type === 'characterData') text(m.target);
        else attrs(m.target);
      }
      watch.takeRecords();
    });
    watch.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ATTRS });
  });
})();

// Views added in 4.1, in every interface language. Needs Playwright Core with Chromium, like dock-layout.cjs.
const { chromium } = require(process.env.PW_CORE || 'playwright-core');
const { pathToFileURL } = require('node:url');
const path = require('node:path'), assert = require('node:assert/strict');
const file = (name) => pathToFileURL(path.resolve(__dirname, '../src/renderer', name)).href;
const { translator, LOCALES } = require('../src/renderer/i18n.js');

function mock({ lang, releases }) {
  window.calls = [];
  const events = {};
  window.fire = (ch, payload) => events[ch]?.forEach((fn) => fn({ payload }));
  const now = Date.now();
  window.sample = {
    settings: { theme: { id: 'soft' }, notchSize: 'regular', language: lang, island: { opacity: 0.5, style: 'solid', bg: '#050507' }, toastMirror: true, toastMuted: [{ id: 'x', name: 'Settings' }], weather: { enabled: true, name: 'Home', lat: 1, lon: 1 } },
    commands: [{ id: 'a', name: 'Terminal', cmd: 'Terminal', icon: 'terminal' }, { id: 'b', name: 'Settings', cmd: 'x', icon: 'terminal' }],
    runtime: { language: lang, packaged: false }, version: '4.1.0'
  };
  const quota = { claude: { short: { used: 72, reset: now + 2.1 * 3600000 }, long: { used: 41, reset: now + 80 * 3600000 }, at: now }, codex: { long: { used: 95, reset: now + 30 * 3600000 }, at: now } };
  const keys = [['island', 'Ctrl+Alt+Space'], ['palette', 'Ctrl+Alt+K'], ['wheel', 'Ctrl+Alt+Q'], ['clipboard', 'Ctrl+Alt+V'], ['ocr', 'Alt+Shift+T'], ['play', ''], ['tasks', '']]
    .map(([id, k]) => ({ id, keys: k, default: k, taken: id === 'palette', types: id === 'wheel' ? '@' : '' }));
  const reply = {
    'keys:get': () => keys, 'keys:reset': () => { keys.forEach((k) => (k.keys = k.default)); return keys; },
    'keys:set': ({ id, keys: next }) => {
      if (next && keys.some((k) => k.id !== id && k.keys === next)) throw 'HoverDock already uses these keys';
      keys.find((k) => k.id === id).keys = next;
      return keys;
    },
    'state:get': () => sample, 'whatsnew:get': () => ({ version: releases[0].version, releases: releases.slice(0, 1), older: releases }),
    'settings:save': (s) => { Object.assign(sample.settings, s); fire('state', sample); return sample; },
    'rec:get': () => ({ settings: { hotkeyClip: 'Alt+F10', hotkeyRecord: 'Alt+F9', replaySeconds: 30 } }), 'voice:get': () => ({ providers: [] }), 'clips:list': () => ({ items: [] }),
    'focus:get': () => ({ mode: 'idle', remaining: 0 }), 'volume:get': () => ({ v: 60, muted: false }), 'apps:list': () => ({ apps: [{ id: 1, name: 'Settings', glyph: 'settings' }] }),
    'tasks:get': () => ({ tasks: [{ id: 1, title: 'Settings', status: 'todo', priority: 3, due: new Date().toLocaleDateString('sv') }, { id: 2, title: 'Open bank account', status: 'todo', priority: 0 }], notes: '' }),
    'media:get': () => ({ media: { has: false } }), 'weather:get': () => null, 'links:list': () => [], 'ai:providers': () => ({ codex: true, claude: true, ollama: true, keys: [] }), 'ai:models': () => ['test-model'],
    'quota:get': () => quota, 'approval:list': () => [], 'toasts:access': () => 'allowed', 'toasts:set': (on) => ({ on: false, access: on ? 'denied' : 'allowed' }),
    'calendar:get': () => ({ links: [{ id: 'k', host: 'calendar.google.com' }], events: [{ name: 'Done', at: now + 3600000, join: 'https://meet.google.com/x' }, { name: 'Trip', at: now + 86400000, allDay: true }] }),
    'prompter:get': () => ({ text: 'Settings\n' + 'A line to read aloud. '.repeat(120), speed: 160, size: 30, hidden: true }), 'prompter:save': (v) => ({ text: 'Settings\n' + 'A line to read aloud. '.repeat(120), speed: 160, size: 30, hidden: true, ...v }),
    'claude:usage': () => null, 'plus:foreground': () => '',
    'opt:scan': () => ({ places: [{ id: 'temp', name: 'Temporary files', desc: 'Left behind by installers and apps', size: 5e8, files: 40, safe: true }, { id: 'bin', name: 'Recycle Bin', desc: 'Deleted files. Emptying it cannot be undone', size: 0, safe: false }], memory: { used: 8e9, total: 16e9 } })
  };
  window.__TAURI__ = {
    core: { invoke: async (_, { ch, args }) => { calls.push([ch, ...args]); return reply[ch] ? reply[ch](...args) : []; } },
    event: { listen: async (ch, f) => { (events[ch] ??= []).push(f); return () => {}; } },
    webviewWindow: { getCurrentWebviewWindow: () => ({ onDragDropEvent() {}, startDragging: async () => {} }) }
  };
}

async function run(browser, lang) {
  const other = lang !== 'en', left = new Set(), errors = [];
  const t = other ? translator(require(`../src/renderer/lang/${lang}.js`)) : (s) => s;
  const context = await browser.newContext({ viewport: { width: 1000, height: 560 }, locale: LOCALES[lang] || 'en-US' });
  await context.addInitScript(mock, { lang, releases: require('../src-tauri/src/features/releases.json') });
  const open = async (name, size) => {
    const page = await context.newPage();
    page.setDefaultTimeout(4000);
    page.on('pageerror', (e) => errors.push(name + ': ' + e.message));
    if (size) await page.setViewportSize(size);
    await page.goto(file(name));
    await page.waitForTimeout(300);
    return page;
  };
  const shot = (page, id) => (process.env.CAPTURE ? page.screenshot({ path: process.env.CAPTURE.replace('.png', `-${lang}-${id}.png`) }) : null);
  const text = (page, s) => page.locator(s).first().textContent();
  // Lists visible English that has no translation. Shown with SCAN=1 while writing translations.
  const scan = async (page, id) => {
    if (!other) return;
    for (const s of await page.evaluate(() => {
      const known = new Set(HD_TEXT.split('\n').map((l) => l.slice(l.indexOf('|') + 1).trim()));
      const out = [], walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) {
        const n = walk.currentNode, p = n.parentElement, s = n.data.trim().replace(/\s+/g, ' ');
        if (!/[A-Za-z]{3}/.test(s) || !p.checkVisibility() || p.closest('script,style,textarea,code,pre,kbd,[data-raw]')) continue;
        if (!known.has(s)) out.push(s);
      }
      for (const n of document.querySelectorAll('[title],[placeholder]')) for (const k of ['title', 'placeholder']) { const s = (n.getAttribute(k) || '').trim().replace(/\s+/g, ' '); if (/[A-Za-z]{3}/.test(s) && n.checkVisibility() && !known.has(s)) out.push('@' + s); }
      return out;
    })) left.add(id + '\t' + s);
  };

  const island = async () => {
    const page = await open('island.html');
    await page.evaluate(() => { document.body.style.background = 'radial-gradient(ellipse at 25% 90%,#475773,#202333 70%)'; });
    const long = 'npm run build\n'.repeat(60);
    await page.evaluate((long) => fire('approvals', [{ id: '1', tool: 'Bash', project: 'HoverDock', cwd: 'C:\\code', detail: long }, { id: '2', tool: 'Edit', project: 'Site', cwd: 'C:\\site', detail: 'index.html' }]), long);
    assert(await page.locator('#askAllow').isDisabled(), 'a new question is locked at first');
    await page.waitForTimeout(750);
    assert(await page.locator('#askAllow').isDisabled(), 'allow waits until the text was read');
    assert(!await page.locator('#askDeny').isDisabled());
    await shot(page, 'ask');
    await scan(page, 'ask');
    const box = await page.locator('#island').boundingBox(), acts = await page.locator('.ask-acts').boundingBox();
    assert(acts.y + acts.height <= box.y + box.height && acts.x + acts.width <= box.x + box.width, 'buttons fit in the island');
    assert(await page.locator('.ask-acts').evaluate((n) => n.scrollWidth <= n.clientWidth + 1));
    await page.locator('#askDetail').evaluate((n) => (n.scrollTop = n.scrollHeight));
    await page.waitForTimeout(80);
    await page.click('#askAllow');
    assert(await page.evaluate(() => calls.some((c) => c[0] === 'approval:answer' && c[1].id === '1' && c[1].answer === 'allow')));
    assert.match(await text(page, '#askTitle'), /Edit/);
    await page.waitForTimeout(600);
    await page.click('#askDeny');
    assert(await page.evaluate(() => calls.some((c) => c[0] === 'approval:answer' && c[1].id === '2' && c[1].answer === 'deny')));
    await page.waitForTimeout(350);
    await page.evaluate(() => fire('hud', { kind: 'brightness', v: 45 }));
    await page.waitForTimeout(350);
    assert.equal(await text(page, '#volPct'), '45');
    await shot(page, 'brightness');
    await page.evaluate(() => fire('notify', { title: 'Settings', text: 'Done', kind: 'message', raw: true, at: Date.now(), actions: [{ id: 'open-app', label: 'Open' }, { id: 'mute-app', label: 'Mute app' }] }));
    await page.waitForTimeout(1900);
    await shot(page, 'message');
    assert.equal(await text(page, '#toastText'), 'Done', 'text of another app is not translated');
    await page.evaluate(() => fire('island:toggle', { tab: 'home', force: true }));
    await page.waitForTimeout(550);
    assert.equal(await page.locator('#ihQuota .q-ring').count(), 2);
    await shot(page, 'home');
    for (const id of ['home', 'music', 'tasks', 'focus', 'clipboard', 'system', 'launcher', 'assistant']) {
      await page.click(`#tabs [data-tab="${id}"]`);
      await page.waitForTimeout(420);
      await scan(page, 'island/' + id);
      if (other) await shot(page, 'tab-' + id);
    }
    await page.click('#tabs [data-tab="tasks"]');
    await page.waitForTimeout(420);
    assert.deepEqual((await page.locator('.tk-title:visible').allTextContents()).sort(), ['Open bank account', 'Settings']);
    await page.close();
  };

  const menu = async (pages) => {
    const page = await open('menu.html', { width: 1000, height: 720 });
    assert.match(await text(page, '.rail-link[data-page=settings]'), new RegExp(t('Settings')));
    for (const id of pages) {
      await page.evaluate((id) => go(id), id);
      await page.waitForTimeout(420);
      const wide = await page.evaluate((id) => { const n = document.querySelector(`.page[data-page="${id}"]`); return n.scrollWidth - n.clientWidth; }, id);
      assert(wide <= 1, `${lang} ${id} is ${wide}px too wide`);
      await scan(page, 'menu/' + id);
      if (process.env.CAPTURE) {
        const tall = await page.evaluate((id) => document.querySelector(`.page[data-page="${id}"]`).scrollHeight, id);
        if (other || ['settings', 'dev', 'studio'].includes(id)) {
          await page.setViewportSize({ width: 1000, height: Math.min(3200, Math.max(720, tall + 60)) });
          await page.waitForTimeout(120);
          await shot(page, 'menu-' + id);
          await page.setViewportSize({ width: 1000, height: 720 });
        }
      }
    }
    if (pages.includes('settings')) {
      await page.evaluate(() => go('settings'));
      assert.equal(await page.evaluate(() => { sample.settings.volume = 0.8; fire('state', sample); return document.querySelector('[data-key=volume]').style.getPropertyValue('--p'); }), '80%');
      await page.locator('#toastSwitch').evaluate((n) => { n.checked = true; n.dispatchEvent(new Event('change')); });
      await page.waitForTimeout(100);
      assert(!await page.locator('#toastSwitch').isChecked(), 'the switch goes back when Windows says no');
      assert.equal(await text(page, '#toastNote'), t('Windows blocked this. Turn on notification access for HoverDock in the window that opened, then try again.'));
      const keyButton = (n) => page.locator('#keyList .hotkey').nth(n);
      const saved = () => page.evaluate(() => calls.filter((c) => c[0] === 'keys:set').map((c) => c[1]));
      await keyButton(5).click();
      await page.keyboard.press('Control+Alt+p');
      await page.waitForTimeout(80);
      assert.deepEqual(await saved(), [{ id: 'play', keys: 'Ctrl+Alt+P' }]);
      assert.deepEqual(await keyButton(5).locator('kbd').allTextContents(), ['Ctrl', 'Alt', 'P']);
      await keyButton(5).click();
      await page.keyboard.press('Escape');
      await page.waitForTimeout(80);
      assert.equal((await saved()).length, 1, 'Esc keeps the keys');
      await keyButton(5).click();
      await page.keyboard.press('Backspace');
      await page.waitForTimeout(80);
      assert.deepEqual((await saved())[1], { id: 'play', keys: '' });
      let said = '';
      page.once('dialog', (d) => { said = d.message(); d.accept(); });
      await keyButton(6).click();
      await page.keyboard.press('Control+Alt+k');
      await page.waitForTimeout(150);
      assert.equal(said, t('HoverDock already uses these keys'));
      assert.deepEqual(await page.evaluate(() => calls.filter((c) => c[0] === 'keys:pause').map((c) => c[1])), [true, false, true, false, true, false, true, false], 'shortcuts rest only while keys are read');
      await page.click('#keysReset');
      const last = page.locator('#setNav button').last();
      await last.click();
      await page.waitForTimeout(700);
      assert(await last.evaluate((n) => n.classList.contains('on')), 'the section link follows the page');
      await page.click('#backupExport');
      assert(await page.evaluate(() => calls.some((c) => c[0] === 'backup:export')));
      await page.evaluate(() => go('studio'));
      assert.equal(await text(page, '#calendars [data-raw]'), 'calendar.google.com');
      await page.locator('#calendars .primary').first().click();
      assert(await page.evaluate(() => calls.some((c) => c[0] === 'calendar:join')));
    }
    await page.close();
  };

  const small = async () => {
    let page = await open('prompter.html', { width: 760, height: 260 });
    await page.keyboard.press(' ');
    await page.waitForTimeout(500);
    assert(await page.locator('#view').evaluate((n) => n.scrollTop > 20), 'the prompter moves');
    assert.match(await text(page, '#text'), /^Settings/);
    await shot(page, 'prompter');
    await scan(page, 'prompter');
    await page.keyboard.press('Escape');
    assert(await page.evaluate(() => calls.some((c) => c[0] === 'prompter:close')));
    await page.close();
    page = await open('ocr.html');
    await scan(page, 'ocr');
    await page.mouse.move(100, 100); await page.mouse.down(); await page.mouse.move(400, 260, { steps: 4 });
    await shot(page, 'ocr');
    await page.mouse.up();
    assert.deepEqual(await page.evaluate(() => calls.filter((c) => c[0] === 'ocr:done')), [['ocr:done', { x: 100, y: 100, w: 300, h: 160 }]]);
    await page.close();
    for (const name of ['wheel.html', 'tidy.html', 'whatsnew.html']) {
      page = await open(name, { width: 560, height: 660 });
      await shot(page, name.replace('.html', ''));
      if (name !== 'whatsnew.html') await scan(page, name);
      await page.close();
    }
  };

  const all = ['home', 'music', 'tasks', 'focus', 'clipboard', 'shelf', 'launcher', 'voice', 'clips', 'system', 'processes', 'optimize', 'performance', 'wallpaper', 'taskbar', 'about', 'live', 'theme'];
  await Promise.all([island(), menu(['settings', 'dev', 'studio']), menu(all.slice(0, 9)), menu(all.slice(9)), small()]);
  await context.close();
  if (process.env.SCAN && left.size) console.log([...left].sort().join('\n'));
  assert.deepEqual(errors, []);
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const results = await Promise.allSettled((process.env.LANGS?.split(',') || Object.keys(LOCALES)).map((lang) => run(browser, lang)));
    for (const r of results) if (r.status === 'rejected') { console.error(r.reason.stack); process.exitCode = 1; }
    if (!process.exitCode) console.log('4.1 views passed');
  } finally { await browser.close(); }
})();

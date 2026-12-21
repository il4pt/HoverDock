const $ = (s) => document.querySelector(s);
const island = $('#island');
const panel = $('#panel');

let state = { commands: [], settings: {} };

const ui = {
  open: false, voice: null, toast: null, drop: false, hud: null, asks: [], rec: null, agent: null, focus: null, music: null,
  hovering: false, passing: false, view: ''
};
let toastTimer = null, hudTimer = null, hoverTimer = null, passTimer = null;
let interactive = false;
let tasksDue = 0;
let shelfCount = 0;

let TABS = ALL_TABS.filter((t) => DEFAULT_TABS.includes(t.id));
let tabKey = '';
function buildTabs(list, first) {
  const want = normalizeTabs(list);
  const key = want.join(',');
  if (key === tabKey) return;
  tabKey = key;
  TABS = want.map((id) => ALL_TABS.find((t) => t.id === id));
  const strip = $('#tabs');
  strip.querySelectorAll('.tab').forEach((b) => b.remove());
  strip.insertAdjacentHTML('afterbegin', TABS.map((t) => `<button class="tab" data-tab="${t.id}" aria-label="${t.title}" data-label="${t.title}" title="${t.title}">${Icon(t.icon)}</button>`).join(''));
  if (!first) {
    if (!want.includes(prevTab)) prevTab = want[0];
    switchTab(want.includes(tab) || tab === 'palette' ? tab : want[0], true);
  }
}
let tab = 'home';
let prevTab = 'home';

Widgets.media($('#player'));
Widgets.monitor($('#hw'));
const procs = Widgets.processes($('#procs'), { compact: true });
const ports = Modules.ports($('#ports'));
Modules.tasks($('#tasksBox'), { compact: true, onFocus: () => switchTab('focus') });
Modules.focus($('#focusBox'), { compact: true });
let clip;
const tabSetup = new Map([
  ['shelf', () => Modules.shelf($('#shelfBox'), { compact: true })],
  ['clipboard', () => { clip = Modules.clipboard($('#clipBox'), { compact: true, limit: 60 }); }],
  ['wallpaper', () => Modules.wallpapers($('#wallBox'), { compact: true })],
  ['launcher', () => Modules.launcher($('#launchBox'), { compact: true, onLaunch: () => setTimeout(collapse, 250) })]
]);
Modules.weather($('#homeWeather'), { compact: true });
let ocrKeys = '';
const readKeys = (list) => { if (Array.isArray(list)) ocrKeys = list.find((k) => k.id === 'ocr')?.keys || ''; };
hd.keys().then(readKeys);
hd.onKeys(readKeys);
const palette = Modules.palette($('#paletteBox'), {
  state: () => state,
  actions: () => [
    ...ALL_TABS.map((t) => ({ icon: t.icon, title: `Open ${t.title}`, sub: 'Island tab', run: () => switchTab(t.id) })),
    { icon: 'timer', title: 'Start a 25 minute focus session', sub: 'Pomodoro', run: () => { hd.focusStart({ mode: 'pomodoro' }); switchTab('focus'); } },
    { icon: 'coffee', title: state.settings.keepAwake ? 'Turn off Keep Awake' : hd.platform === 'darwin' ? 'Keep the Mac awake' : 'Keep the PC awake', sub: 'Prevents sleep and screen off', run: () => hd.saveSettings({ keepAwake: !state.settings.keepAwake }) },
    { icon: state.settings.sounds ? 'mute' : 'volume', title: state.settings.sounds ? 'Mute HoverDock sounds' : 'Unmute HoverDock sounds', run: () => hd.saveSettings({ sounds: !state.settings.sounds }) },
    { icon: 'volume', title: 'Mute / unmute system volume', run: () => hd.toggleMute() },
    { icon: 'replay', title: 'Save clip (Instant Replay)', sub: 'Saves the last moments of your screen', run: () => hd.recClip() },
    { icon: 'record', title: ui.rec ? 'Stop recording' : 'Start screen recording', sub: 'Screen + sound', run: () => hd.recRecord() },
    { icon: 'film', title: 'Open clips', sub: 'Opens HoverDock', run: () => hd.openMenu('clips') },
    { icon: 'fan', title: 'Fan & power profiles', sub: 'Opens HoverDock', run: () => hd.openMenu('performance') },
    ...(hd.platform === 'win32' ? [{ icon: 'text', title: 'Copy text from the screen', sub: ocrKeys, run: () => { collapse(); hd.ocrStart(); } }] : []),
    { icon: 'play', title: 'Open the prompter', sub: 'Scrolls your text under the camera', run: () => { collapse(); hd.prompterOpen(); } },
    { icon: 'palette', title: 'Change theme', sub: 'Opens HoverDock', run: () => hd.openMenu('theme') },
    { icon: 'settings', title: 'Settings', sub: 'Opens HoverDock', run: () => hd.openMenu('settings') }
  ],
  openTab: (t) => switchTab(t),
  onDone: () => {},
  onClose: () => (paletteOnly ? collapse() : switchTab(prevTab))
});
let paletteOnly = false;

buildTabs(DEFAULT_TABS, true);
$('#btnSearch').innerHTML = Icon('search');
$('#btnMic').innerHTML = Icon('mic');
$('#btnAwake').innerHTML = Icon('coffee');
$('#btnMenu').innerHTML = Icon('settings');
$('#btnClose').innerHTML = Icon('x');
$('#dropIc').innerHTML = Icon('drop');
document.querySelector('.peek-ctrl [data-m=prev]').innerHTML = Icon('prev');
document.querySelector('.peek-ctrl [data-m=next]').innerHTML = Icon('next');

let actx;
function sound(kind = 'pop', up = true) {
  if (!state.settings.sounds) return;
  try {
    actx = actx || new AudioContext();
    const t = actx.currentTime;
    const vol = Math.max(0.0002, 0.12 * (state.settings.volume ?? 0.6));
    const tone = (f1, f2, start, dur, type = 'sine', gainMul = 1) => {
      const o = actx.createOscillator(), g = actx.createGain();
      o.type = type;
      o.frequency.setValueAtTime(f1, t + start);
      o.frequency.exponentialRampToValueAtTime(f2, t + start + dur * 0.6);
      g.gain.setValueAtTime(0.0001, t + start);
      g.gain.exponentialRampToValueAtTime(vol * gainMul, t + start + 0.02);
      g.gain.exponentialRampToValueAtTime(0.0001, t + start + dur);
      o.connect(g).connect(actx.destination);
      o.start(t + start);
      o.stop(t + start + dur + 0.02);
    };
    if (kind === 'chime') { tone(880, 880, 0, 0.35, 'sine', 0.8); tone(1320, 1320, 0.12, 0.45, 'sine', 0.7); }
    else if (up) tone(520, 880, 0, 0.2);
    else tone(760, 420, 0, 0.2);
  } catch {}
}

function setInteractive(on) {
  if (on === interactive) return;
  interactive = on;
  hd.setInteractive(on);
}
function overIsland(x, y) {
  const r = island.getBoundingClientRect();
  const pad = ui.open || ui.toast || ui.asks.length ? 0 : 14;
  return x >= r.left - pad && x <= r.right + pad && y <= r.bottom + pad;
}
let lastMove = null;
function pointerAt(x, y) {
  const now = performance.now();
  const speed = lastMove ? Math.abs(x - lastMove.x) / Math.max(1, now - lastMove.t) : 0;
  lastMove = { x, t: now };
  if (moving) return;
  let over = overIsland(x, y);
  if (over && !ui.hovering && !ui.open && !ui.asks.length && speed > 1.6 && y < 30) {
    passBy();
    over = false;
  }
  if (ui.passing) over = false;
  setInteractive(over);
  setHover(over);
}
function pointerOut() {
  setInteractive(false);
  setHover(false);
}
if (hd.platform === 'darwin') {
  // Reported by the app: WebKit sends no mouse moves while another app is in front.
  hd.onPointer((p) => { if (p.inside) pointerAt(p.x, p.y); else { lastMove = null; if (!moving) pointerOut(); } });
} else {
  window.addEventListener('mousemove', (e) => pointerAt(e.clientX, e.clientY));
  document.addEventListener('mouseleave', pointerOut);
}
function passBy() {
  ui.passing = true;
  island.classList.add('passing');
  clearTimeout(passTimer);
  passTimer = setTimeout(() => { ui.passing = false; island.classList.remove('passing'); }, 900);
}
function setHover(on) {
  if (on === ui.hovering) return;
  ui.hovering = on;
  render();
  clearTimeout(hoverTimer);
  if (on && !ui.open && state.settings.openOnHover && ui.view !== 'peek') hoverTimer = setTimeout(() => ui.hovering && open(), 280);
}

hd.onCursor((p) => { if (!interactive && ui.open && overIsland(p.x, p.y)) setInteractive(true); });

hd.onHz((m) => {
  if (m.type === 'enter') { setInteractive(true); setHover(true); }
  if (m.type === 'pass') passBy();
  if (m.type === 'drag-enter') { ui.drop = true; render(); }
  if (m.type === 'drag-leave') { ui.drop = false; render(); }
  if (m.type === 'drop') { ui.drop = false; render(); if(m.paths?.length) showShelfReturn(); }
});

let moving = false, moveStart = null;
island.addEventListener('mousedown', (e) => {
  if (ui.open || e.button !== 0 || e.target.closest('button, .v-ask')) return;
  moveStart = { x: e.screenX, off: state.settings.notchOffset || 0, moved: false };
});
window.addEventListener('mousemove', (e) => {
  if (!moveStart) return;
  const dx = e.screenX - moveStart.x;
  if (!moveStart.moved && Math.abs(dx) < 6) return;
  moveStart.moved = true;
  moving = true;
  island.classList.add('moving');
  const max = screen.width / 2 - 140;
  const off = Math.max(-max, Math.min(max, moveStart.off + dx));
  state.settings.notchOffset = off;
  hd.islandOffset(off);
});
window.addEventListener('mouseup', () => {
  if (moveStart && moveStart.moved) {
    hd.hz({ type: 'move-end', offset: state.settings.notchOffset });
    setTimeout(() => { moving = false; island.classList.remove('moving'); reportPill(); }, 50);
    moveStart.suppressClick = true;
  }
  setTimeout(() => (moveStart = null), 0);
});

const DIMS = { assist:[238,32], voice: [470, 96], ask: [540, 210], agent: [300, 30], idle: [56, 12], live: [210, 28], peek: [400, 70], focus: [230, 30], rec: [150, 28], key: [200, 40], vol: [260, 40], drop: [460, 110], toast: [460, 104] };
function currentView() {
  if (ui.open) return 'open';
  if (ui.asks.length) return 'ask';
  if (ui.voice) return 'voice';
  if (ui.toast) return 'toast';
  if (ui.drop) return 'drop';
  if (ui.hud) return ['volume', 'brightness'].includes(ui.hud.kind) ? 'vol' : 'key';
  if (ui.rec) return 'rec';
  if (ui.agent) return 'agent';
  if (ui.assist) return 'assist';
  if (ui.focus) return 'focus';
  if (ui.music) return ui.hovering && state.settings.hoverPeek !== false ? 'peek' : 'live';
  return 'idle';
}
let settleTimer = null;
function render() {
  const view = currentView();
  if (view === 'open' && tab === 'home' && !favoritesReady) {
    favoritesReady = true;
    hd.apps().then(renderFavorites).catch(() => { favoritesReady = false; });
  }
  const prev = ui.view;
  ui.view = view;
  island.classList.toggle('hovering', ui.hovering);
  if (view !== prev) {
    island.classList.remove('ask','assist','agent', 'voice', 'idle', 'live', 'peek', 'focus', 'rec', 'key', 'vol', 'drop', 'toast', 'open', 'closing');
    island.classList.add(view);
    if (prev === 'open' || prev === 'ask' || prev === 'toast' || prev === 'peek' || prev === 'drop' || prev === 'voice') island.classList.add('closing');
  }
  island.style.height = view === 'open' ? panelHeight() + 'px' : '';
  clearTimeout(settleTimer);
  if (view === 'open') settleTimer = setTimeout(() => island.classList.add('settled'), 900);
  else island.classList.remove('settled');
  procs[view === 'open' && tab === 'system' && sysTab === 'procs' ? 'start' : 'stop']();
  hd.islandState({ open: view === 'open', hover: ui.hovering && view !== 'drop' });
  reportPill();
}
function reportPill() {
  const view = ui.view === 'open' ? 'idle' : ui.view;
  const [w,h] = view==='idle' && ui.hovering ? [440,112] : view==='focus' && ui.music ? [370,34] : DIMS[view] || DIMS.idle;
  const cx = window.innerWidth / 2 + nx;
  hd.pillRect({
    pill: { x: cx - Math.max(w, 80) / 2 - 10, w: Math.max(w, 80) + 20, h: Math.max(h, 14) + 8 },
    drop: { x: cx - 250, w: 500, h: 150 }
  });
}
function fitDock() {
  const base = ['home','focus'].includes(tab) && $('#tabEditor').hidden ? Math.min(888, Math.max(668, 323 + TABS.length * 39)) : 888;
  const scale = Math.min(state.settings.notchSize === 'compact' ? .88 : 1, Math.max(1,innerWidth - 40) / base);
  const width = Math.max(1,Math.floor(base * scale));
  island.style.setProperty('--dock-width', width + 'px');
  panel.style.width=base+'px';
  panel.style.zoom = width / base;
  panel.style.setProperty('--dock-limit', Math.floor((innerHeight - 24) * base / width) + 'px');
  refit();
}
function panelHeight() {
  return Math.min(innerHeight - 24, Math.ceil(panel.offsetHeight * Number(panel.style.zoom || 1)));
}
function refit() {
  if (ui.open) requestAnimationFrame(() => (island.style.height = panelHeight() + 'px'));
}
new ResizeObserver(refit).observe(panel);

let nx = 0;
hd.onNx((v) => { nx = v; document.documentElement.style.setProperty('--nx', v + 'px'); reportPill(); });

function open(toTab) {
  if (toTab) switchTab(toTab, true);
  if (ui.open) return;
  clearTimeout(passTimer); ui.passing = false; island.classList.remove('passing');
  ui.open = true;
  ui.toast = null;
  island.classList.remove('attention', 'with-acts');
  clearTimeout(toastTimer);
  render();
  sound('pop', true);
  hd.focusIsland();
}
function closeTabEditor(restore=false) {
  const editor=$('#tabEditor');
  if(editor.hidden)return;
  editor.hidden=true;fitDock();
  $('#editTabs').setAttribute('aria-expanded','false');
  if(restore)$('#editTabs').focus({preventScroll:true});
  refit();
}
function collapse() {
  hideTools();
  closeTabEditor();
  if (!ui.open && !ui.toast) return;
  if (ui.open) sound('pop', false);
  $('#shelfReturn').hidden=true;
  ui.open = false;
  $('#launchBox')?.dispatchEvent(new Event('dock-reset'));
  ui.toast = null;
  paletteOnly = false;
  island.classList.remove('attention', 'with-acts');
  render();
  clearTimeout(trimTimer);
  trimTimer = setTimeout(() => { if (!ui.open) hd.trim(); }, 20000);
}
let trimTimer = null;

island.addEventListener('click', (e) => {
  if (ui.open) return;
  if (moveStart && moveStart.suppressClick) return;
  if (e.target.closest('.peek-ctrl, .toast-acts, .v-ask')) return;
  e.stopPropagation();
  if (ui.view === 'assist') { open('assistant'); return; }
  if (ui.view === 'rec') { hd.recRecord(); return; }
  if (ui.view === 'agent') { open('agent'); return; }
  if (ui.view === 'voice') { if (island.dataset.vstage === 'listening') Voice.listen(); else if (island.dataset.vstage !== 'thinking') { ui.voice = null; render(); } return; }
  clearTimeout(toastTimer);
  const v = ui.view;
  open(v === 'live' || v === 'peek' ? 'music' : v === 'focus' ? 'focus' : v === 'drop' ? 'shelf' : undefined);
});
island.addEventListener('wheel', (e) => {
  if (ui.open || ui.view === 'ask') return;
  const cur = (volume && volume.v) ?? 50;
  hd.setVolume(Math.max(0, Math.min(100, cur + (e.deltaY < 0 ? 4 : -4))) / 100);
}, { passive: true });
document.querySelectorAll('.peek-ctrl button').forEach((b) => b.addEventListener('click', (e) => {
  e.stopPropagation();
  b.animate([{ transform: 'scale(.8)' }, { transform: 'scale(1)' }], { duration: 300, easing: 'cubic-bezier(.32,1.42,.48,1)' });
  hd.mediaCmd(b.dataset.m);
}));
$('#btnClose').addEventListener('click', (e) => { e.stopPropagation(); collapse(); });
$('#btnMenu').addEventListener('click', (e) => { e.stopPropagation(); hd.openMenu(); collapse(); });
$('#btnMic').addEventListener('click', (e) => { e.stopPropagation(); collapse(); Voice.listen('command'); });
$('#btnSearch').addEventListener('click', (e) => { e.stopPropagation(); openPalette(false); });
$('#btnSound').addEventListener('click', (e) => { e.stopPropagation(); hd.saveSettings({ sounds: !state.settings.sounds }); });
$('#btnAwake').addEventListener('click', (e) => { e.stopPropagation(); hd.saveSettings({ keepAwake: !state.settings.keepAwake }); });
$('#heroNp').addEventListener('click', (e) => { e.stopPropagation(); switchTab('music'); });
document.addEventListener('keydown', (e) => {
  if (e.defaultPrevented) return;
  if (e.key==='Escape' && !$('#toolRow').hidden){hideTools();refit();return;}
  if (e.target.closest('#assistant') && e.key!=='Escape' && !e.ctrlKey && !e.metaKey)return;
  if (!$('#tabEditor').hidden) {
    if (e.key === 'Escape') { e.preventDefault(); closeTabEditor(true); }
    return;
  }
  if (ui.open && tab === 'launcher' && e.key === '/' && !e.target.closest('input,textarea,[contenteditable]')) {
    e.preventDefault(); $('#dockFind')?.focus(); return;
  }
  if (e.key === 'Escape') {
    if (tab === 'palette') palette.el.querySelector('input').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }));
    else collapse();
  }
  if (ui.open && (e.ctrlKey || e.metaKey) && (e.key === 'ArrowRight' || e.key === 'ArrowLeft')) step(e.key === 'ArrowRight' ? 1 : -1);
  if (ui.open && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openPalette(false); }
});

hd.onToggle((arg) => {
  if (arg && typeof arg === 'object') {
    if (arg.palette) return ui.open && tab === 'palette' ? collapse() : openPalette(!ui.open);
    if (arg.tab) return !arg.force && ui.open && tab === arg.tab ? collapse() : open(arg.tab);
  }
  if (arg === true) return open();
  return ui.open ? collapse() : open();
});
hd.onCollapse(() => ui.open && collapse());

$('.dock-mark').onclick = () => switchTab('home');
let sysTab = 'hw';
function switchTab(name, silent) {
  closeTabEditor();
  const order = [...ALL_TABS.map((t) => t.id), 'palette'];
  const from = order.indexOf(tab);
  const to = order.indexOf(name);
  if (to < 0) return;
  if (name !== 'palette' && tab !== 'palette') prevTab = name;
  else if (name === 'palette' && tab !== 'palette') prevTab = tab;
  if (tabSetup.has(name)) {
    tabSetup.get(name)();
    tabSetup.delete(name);
  }
  if (tab === 'launcher' && name !== tab) $('#launchBox')?.dispatchEvent(new Event('dock-reset'));
  tab = name;
  if(name!=='shelf')$('#shelfReturn').hidden=true;
  island.dataset.tab = name;
  $('#askNow').hidden=TABS.some(t=>t.id==='assistant');
  hideTools();fitDock();
  if(name==='assistant') window.startAssistant?.();
  document.querySelectorAll('#tabs [data-tab]').forEach(t => {
    t.classList.toggle('active', t.dataset.tab === name);
    t.setAttribute('aria-pressed', String(t.dataset.tab === name));
  });
  document.querySelectorAll('.view').forEach((v) => {
    const on = v.dataset.view === name;
    v.classList.toggle('active', on);
    v.classList.toggle('from-up', on && to < from);
  });
  const current = $('#tabs .active');
  if (current) {
    const strip = $('#tabs');
    const start = current.offsetLeft, end = start + current.offsetWidth;
    if (start < strip.scrollLeft) strip.scrollLeft = start;
    else if (end > strip.scrollLeft + strip.clientWidth) strip.scrollLeft = end - strip.clientWidth;
  }
  $('.views').scrollTop = 0;
  const title = $('#tabTitle');
  title.textContent = name === 'palette' ? 'Command Palette' : ALL_TABS[to].title;
  title.classList.remove('swap'); void title.offsetWidth; title.classList.add('swap');
  if (name === 'system' && sysTab === 'ports') ports.start();
  render();
  if (name === 'clipboard') setTimeout(() => { if (tab === 'clipboard' && $('#tabEditor').hidden) clip.focusInput(); }, 60);
}
function step(dir) {
  const i = TABS.findIndex((t) => t.id === tab);
  if (i < 0) return switchTab(TABS[dir>0 ? 0 : TABS.length-1].id);
  switchTab(TABS[(i + dir + TABS.length) % TABS.length].id);
}
function openPalette(only) {
  paletteOnly = only;
  switchTab('palette', true);
  if (!ui.open) open();
  palette.open();
}
$('#tabs').addEventListener('click', (e) => {
  const t = e.target.closest('[data-tab]');
  if (!t) return;
  e.stopPropagation();
  switchTab(t.dataset.tab);
});
document.querySelectorAll('[data-tab]:not(#tabs [data-tab]):not(#island)').forEach((t) => t.addEventListener('click', (e) => { e.stopPropagation(); switchTab(t.dataset.tab); }));
let wheelLock = 0;
panel.addEventListener('wheel', (e) => {
  if (!$('#tabEditor').hidden) return;
  if (tab==='assistant' && e.target.closest('#assistant'))return;
  if (tab === 'palette' || e.target.closest('.views') && $('.views').scrollHeight > $('.views').clientHeight + 1) return;
  for (let n = e.target; n && n !== panel; n = n.parentElement) {
    if (n.scrollHeight > n.clientHeight + 2 && /(auto|scroll)/.test(getComputedStyle(n).overflowY)) return;
  }
  if (Date.now() < wheelLock || Math.abs(e.deltaY) < 20) return;
  wheelLock = Date.now() + 450;
  step(e.deltaY > 0 ? 1 : -1);
}, { passive: true });
document.querySelectorAll('#sysSeg button').forEach((b) => b.addEventListener('click', (e) => {
  e.stopPropagation();
  sysTab = b.dataset.s;
  document.querySelectorAll('#sysSeg button').forEach((x) => x.classList.toggle('on', x === b));
  document.querySelectorAll('.sys-v').forEach((v) => v.classList.toggle('hide', v.dataset.s !== sysTab));
  if (sysTab === 'ports') ports.start();
  render();
}));

let favoritesReady = false;
function renderFavorites({apps = []}) {
  const bar = $('#favorites');
  bar.replaceChildren();
  for (const app of apps.filter(x => x.exists !== false).slice(0, 5)) {
    const b = document.createElement('button');
    b.title = app.name;
    const label = document.createElement('span');
    label.textContent = app.name;
    if (app.icon) {
      const image = new Image();
      image.src = app.icon; image.alt = '';
      b.append(image);
    } else b.innerHTML = Icon(app.glyph || 'app');
    b.append(label);
    b.onclick = () => { hd.appLaunch(app.id); collapse(); };
    bar.append(b);
  }
  const launcher = document.createElement('button');
  launcher.className = 'favorites-all';
  launcher.innerHTML = Icon('grid')+'<span>All apps</span>';
  launcher.onclick = () => switchTab('launcher');
  bar.append(launcher);
}
hd.onApps(data => { if (favoritesReady) renderFavorites(data); });
function renderToday(d) {
  const t = new Date();
  const todayKey = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`;
  const open = d.tasks.filter((x) => x.status !== 'done');
  tasksDue = open.filter((x) => x.due && x.due <= todayKey).length;
  const list = open.sort((a, b) => (a.due || '9999').localeCompare(b.due || '9999') || b.priority - a.priority).slice(0, 3);
  $('#glanceTask').textContent = list[0]?.title || 'No open tasks';
  $('#nextTask').textContent = list[0]?.title || 'No open tasks';
  const box = $('#homeToday');
  box.innerHTML = `<h4>Up next <button>All tasks</button></h4>` + (list.length
    ? list.map((x) => `<div class="today-row"><i style="background:${x.priority ? Modules.PRIO[x.priority].color : 'var(--accent)'}"></i><span></span><small>${x.due ? Modules.dueLabel(x.due) : ''}</small></div>`).join('')
    : '<div class="today-empty">No open tasks.</div>');
  box.querySelectorAll('.today-row span').forEach((s, i) => (s.textContent = list[i].title));
  box.querySelector('h4 button').addEventListener('click', (e) => { e.stopPropagation(); switchTab('tasks'); });
  updateBadge();
}
hd.onTasks(renderToday);
hd.tasks().then(renderToday);
hd.onShelf((items) => { shelfCount = items.length; updateBadge(); });
hd.shelf().then((items) => { shelfCount = items.length; updateBadge(); });
function updateBadge() {
  const on = state.settings.pillBadges !== false && tasksDue > 0;
  island.classList.toggle('has-badge', on);
  $('#badge').textContent = tasksDue;
  const chips = [];
  if (tasksDue) chips.push(`<span class="due">${Icon('flag')}${tasksDue}</span>`);
  if (shelfCount) chips.push(`<span>${Icon('inbox')}${shelfCount}</span>`);
  if (state.settings.keepAwake) chips.push(`<span>${Icon('coffee')}</span>`);
  $('#ihChips').innerHTML = chips.join('');
}

const KIND = { message: '', upcoming: 'starts soon', ok: 'started', done: 'done', busy: 'running', error: 'error', attention: 'needs you' };
const KIND_ICON = { message: 'bell', upcoming: 'calendar', ok: 'play', done: 'check', busy: 'refresh', error: 'info', attention: 'bell' };
function actionButtons(container, n) {
  container.innerHTML = '';
  (n.actions || []).forEach((a, i) => {
    const b = document.createElement('button');
    b.textContent = a.label;
    if (i === 0) b.classList.add('primary');
    b.addEventListener('click', (e) => {
      e.stopPropagation();
      hd.notifyAction(a);
      if (ui.toast) { ui.toast = null; island.classList.remove('attention', 'with-acts'); render(); }
    });
    container.appendChild(b);
  });
  if (n.actions && n.actions.length) {
    const ok = document.createElement('button');
    ok.textContent = 'OK';
    ok.addEventListener('click', (e) => {
      e.stopPropagation();
      if (ui.toast) { ui.toast = null; island.classList.remove('attention', 'with-acts'); render(); }
      $('#notice').classList.remove('show');
    });
    container.appendChild(ok);
  }
}
hd.onNotify((n) => showNotify(n));
function showNotify(n) {
  $('#noticeTitle').textContent = [n.title, KIND[n.kind]].filter(Boolean).join(' · ');
  $('#noticeText').textContent = n.text;
  // Text from other apps and people is shown as it is.
  for (const id of ['#toastTitle', '#toastText', '#noticeTitle', '#noticeText']) $(id).toggleAttribute('data-raw', !!n.raw);
  actionButtons($('#noticeActs'), n);
  if (!n.actions || !n.actions.length) {
    const ok = document.createElement('button');
    ok.textContent = 'OK';
    ok.className = 'primary';
    ok.addEventListener('click', (e) => { e.stopPropagation(); $('#notice').classList.remove('show'); });
    $('#noticeActs').appendChild(ok);
  }
  $('#notice').classList.add('show');
  $('#statusLabel').textContent = n.kind === 'busy' ? 'Working…' : 'Ready';
  if (!n.quiet) sound(n.sound === 'chime' ? 'chime' : 'pop', true);

  if (!ui.open) {
    $('#toastTitle').textContent = n.title;
    $('#toastKind').textContent = KIND[n.kind] || '';
    $('#toastText').textContent = n.text;
    $('#toastSt').className = 'st ' + n.kind;
    $('#toastIc').className = 'v-tile k-' + n.kind;
    $('#toastIc').innerHTML = Icon(KIND_ICON[n.kind] || 'bell');
    actionButtons($('#toastActs'), n);
    island.classList.toggle('with-acts', !!(n.actions && n.actions.length));
    island.classList.toggle('attention', n.kind === 'attention');
    ui.toast = n;
    render();
    clearTimeout(toastTimer);
    const ms = n.sticky ? 20000 : n.actions && n.actions.length ? 9000 : n.kind === 'busy' ? 8000 : 3200;
    toastTimer = setTimeout(() => { ui.toast = null; island.classList.remove('attention', 'with-acts'); render(); }, ms);
  }
}
island.addEventListener('mouseenter', () => { if (ui.toast && !ui.toast.sticky) clearTimeout(toastTimer); });
island.addEventListener('mouseleave', () => {
  if (!ui.toast || ui.toast.sticky) return;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { ui.toast = null; island.classList.remove('attention', 'with-acts'); render(); }, 2500);
});

let volume = null;
hd.onHud((h) => {
  if (h.kind === 'volume' || h.kind === 'brightness') {
    $('#volIc').innerHTML = Icon(h.kind === 'brightness' ? 'sun' : h.muted || h.v === 0 ? 'mute' : 'volume');
    document.querySelector('.v-vol').classList.toggle('bright', h.kind === 'brightness');
    $('#volFill').style.width = (h.muted ? 0 : h.v) + '%';
    $('#volPct').textContent = h.muted ? '—' : h.v;
    document.querySelector('.v-vol').classList.toggle('muted', !!h.muted);
  } else {
    $('#keyCap').textContent = h.kind === 'caps' ? 'A' : '1';
    $('#keyName').textContent = h.kind === 'caps' ? 'Caps Lock' : 'Num Lock';
    $('#keyState').textContent = h.on ? 'On' : 'Off';
    document.querySelector('.v-key').classList.toggle('off', !h.on);
    const cap = $('#keyCap');
    cap.style.animation = 'none'; void cap.offsetWidth; cap.style.animation = '';
  }
  ui.hud = h;
  render();
  clearTimeout(hudTimer);
  hudTimer = setTimeout(() => { ui.hud = null; render(); }, 1600);
});
function renderVolume(v) {
  if (!Number.isFinite(v?.v)) return;
  volume = v;
  $('#audioMuted').hidden=!v.muted;
  $('#volRange').value = v.v;
  $('#volRange').style.setProperty('--played',(v.muted ? 0 : v.v)+'%');
  $('#volLabel').textContent = v.muted ? 'Muted' : v.v + '%';
  $('#muteBtn').innerHTML = Icon(v.muted ? 'mute' : 'volume');
  $('#muteBtn').classList.toggle('on', v.muted);
}
hd.onVolume(renderVolume);
hd.getVolume().then(renderVolume);
$('#volRange').addEventListener('input', (e) => { e.target.style.setProperty('--played', e.target.value+'%'); hd.setVolume(Number(e.target.value) / 100); });
$('#muteBtn').addEventListener('click', (e) => { e.stopPropagation(); hd.toggleMute(); });

let musicGone = null;
Widgets.mediaState.listeners.add(({ media, art }) => {
  const playing = !!(media.has && media.title && media.playing);
  island.classList.toggle('playing', playing);
  const src = art && art.key === media.key ? art.art : '';
  for (const img of document.querySelectorAll('.live-art, .peek-art')) if (img.getAttribute('src') !== src) img.setAttribute('src', src);
  for(const img of document.querySelectorAll('.widget-song img,#focusTrack img')){
    if(src && img.getAttribute('src')!==src)img.src=src;
    img.hidden=!src;
  }
  $('#focusTrack').hidden=!(media.has && playing && state.settings.showNowPlaying!==false);
  $('#focusTrack span').textContent=media.title||'';
  $('.widget-song b').textContent=media.has ? media.title : 'Nothing playing';
  $('.widget-song small:last-child').textContent=media.has ? media.artist : 'Open player';
  $('#liveName').textContent = media.title || '';
  $('#peekTitle').textContent = media.title || '';
  $('#peekArtist').textContent = media.artist || '';
  document.querySelector('.peek-ctrl [data-m=toggle]').innerHTML = Icon(media.playing ? 'pause' : 'play');

  const np = $('#heroNp');
  np.classList.toggle('show', !!(media.has && media.title));
  np.classList.toggle('playing', playing);
  $('#heroNpText').textContent = media.has ? `${media.title}${media.artist ? ' — ' + media.artist : ''}` : '';

  const show = state.settings.showNowPlaying !== false && media.has && media.title && (playing || (ui.music && ui.view === 'peek'));
  clearTimeout(musicGone);
  if (show) {
    if (!ui.music) { ui.music = 'on'; render(); }
    return;
  }
  if (ui.music) musicGone = setTimeout(() => { ui.music = null; render(); }, 2500);
});
setInterval(() => {
  const m = Widgets.mediaState.media;
  if (ui.view !== 'peek' || !m || !m.has || !m.dur) return;
  const base = m.updated > 0 ? m.updated : m.received;
  const pos = Math.min(m.dur, m.pos + (m.playing ? Date.now() - base : 0));
  $('#peekFill').style.width = (pos / m.dur) * 100 + '%';
}, 500);
new MutationObserver(() => {
  const t = $('#player').style.getPropertyValue('--tint');
  if (t) document.documentElement.style.setProperty('--tint', t);
}).observe($('#player'), { attributes: true, attributeFilter: ['style'] });

let recTick = null;
function renderRecPill(r) {
  const next = r && r.recording ? r.recording.at : null;
  clearInterval(recTick);
  if (next) {
    const tick = () => { const s = Math.floor((Date.now() - next) / 1000); $('#recTime').textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
    tick();
    recTick = setInterval(tick, 1000);
  }
  if (next !== ui.rec) { ui.rec = next; render(); }
}
hd.onRec(renderRecPill);
hd.rec().then(renderRecPill);

hd.onFocus((f) => renderFocus(f));
hd.focus().then((f) => renderFocus(f));
function renderFocus(f) {
  const active = f && f.mode !== 'idle';
  const next = active ? f : null;
  const changed = !!next !== !!ui.focus;
  ui.focus = next;
  if (active) {
    const ms = f.mode === 'stopwatch' ? f.elapsed : f.remaining;
    const s = Math.round(ms / 1000);
    $('#pfTime').textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
    $('#pfTask').textContent = f.taskTitle || (f.mode === 'pomodoro' ? (f.phase === 'work' ? 'Focus' : 'Break') : f.mode === 'countdown' ? 'Timer' : 'Stopwatch');
    const pct = f.mode === 'stopwatch' ? (f.elapsed % 60000) / 60000 : f.total ? 1 - f.remaining / f.total : 0;
    document.querySelector('.pf-ring .fg').style.strokeDashoffset = String(50.27 * (1 - pct));
    island.classList.toggle('paused', !f.running);
    island.classList.toggle('brk', f.mode === 'pomodoro' && f.phase !== 'work');
  }
  $('.widget-time strong').textContent=active ? $('#pfTime').textContent : '25:00';
  $('.widget-time span').textContent=active ? $('#pfTask').textContent : 'Start a session';
  if (changed) render();
}

function tick() {
  const d = new Date();
  const hr = d.getHours();
  const hello = hr < 5 ? 'Good night' : hr < 12 ? 'Good morning' : hr < 18 ? 'Good afternoon' : 'Good evening';
  $('#greet').textContent = hello;
  const time = d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  $('#dockClock').textContent = time;
  $('#clock').textContent = d.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' });
  $('#ihTime').textContent = time;
}
setInterval(tick, 5000);
hd.onStats((s) => {
  const h = Math.floor(s.uptime / 3600), m = Math.floor((s.uptime % 3600) / 60);
  $('#hwUptime').textContent = `Up ${h}h ${m}m`;
});

let islandImgVer = -1;
async function applyIsland(i) {
  const r = document.documentElement.style;
  r.setProperty('--isl-bg', i.bg || '#050507');
  r.setProperty('--isl-op', i.opacity ?? 1);
  r.setProperty('--glow-a', i.glow === 'off' ? 0 : i.glowStrength ?? 0.24);
  r.setProperty('--glow', i.glow === 'accent' ? 'var(--accent)' : i.glow === 'custom' ? i.glowColor || '#9d7bff' : 'var(--tint)');
  r.setProperty('--isl-dim', i.imageDim ?? 0.45);
  r.setProperty('--isl-blur', (i.imageBlur || 0) + 'px');
  island.classList.toggle('st-lights', i.style === 'lights');
  island.classList.toggle('st-image', i.style === 'image' && !!i.image);
  if (i.image && i.imageVer !== islandImgVer) {
    islandImgVer = i.imageVer;
    const url = await hd.islandImage();
    document.querySelector('.ib-img').style.backgroundImage = url ? `url("${url}")` : '';
  }
}

function applyState(s) {
  state = s;
  const st = s.settings;

  document.documentElement.style.setProperty('--spd', { slow: 1.45, normal: 1, fast: 0.65 }[st.animSpeed] || 1);
  document.documentElement.classList.toggle('size-compact', st.notchSize === 'compact');
  fitDock();
  $('#btnSound').innerHTML = Icon(st.sounds ? 'volume' : 'mute');
  $('#btnSound').classList.toggle('muted', !st.sounds);
  $('#btnAwake').classList.toggle('on', !!st.keepAwake);
  $('#btnAwake').title = st.keepAwake ? 'Keep awake is on' : 'Keep awake';
  buildTabs(st.islandTabs);
  Theme.apply(st.theme);
  applyIsland(st.island || {});
  layoutHome(st.homeWidgets);
  updateBadge();
  tick();
  Widgets.mediaState.listeners.forEach((f) => f(Widgets.mediaState));
  render();
}
hd.onState(applyState);
hd.getState().then(applyState);
window.addEventListener('resize', () => { fitDock(); reportPill(); });
fitDock();
requestAnimationFrame(() => switchTab(TABS[0].id, true));

let voiceHide = null;
const Voice = VoiceClient({
  show(stage, title, sub = '', acts = []) {
    clearTimeout(voiceHide);
    if (ui.open) collapse();
    ui.voice = { stage };
    island.dataset.vstage = stage;
    $('#voStatus').textContent = title;
    $('#voSub').textContent = sub;
    const box = $('#voActs');
    box.innerHTML = '';
    for (const a of acts) {
      const b = document.createElement('button');
      b.textContent = a.label;
      b.addEventListener('click', (e) => { e.stopPropagation(); a.run(); ui.voice = null; render(); });
      box.appendChild(b);
    }
    render();
  },
  hide(ms) {
    clearTimeout(voiceHide);
    voiceHide = setTimeout(() => { ui.voice = null; delete island.dataset.vstage; render(); }, ms);
  },
  level: (v) => island.style.setProperty('--vlvl', v.toFixed(3)),
  talking: (on) => island.classList.toggle('vtalk', !!on),
  sound: (up) => sound('pop', up),
  settings: () => state.settings
});
hd.onVoiceListen((mode) => Voice.listen(mode));

document.querySelectorAll('[data-pic]').forEach((el) => (el.innerHTML = Icon(el.dataset.pic)));
document.querySelectorAll('.pw-tile').forEach((b) => b.addEventListener('click', (e) => {
  e.stopPropagation();
  const act = b.dataset.act;
  if (b.classList.contains('warn') && !b.classList.contains('sure')) {
    document.querySelectorAll('.pw-tile.sure').forEach((x) => { x.classList.remove('sure'); x.querySelector('b').textContent = x.dataset.label; });
    b.dataset.label = b.dataset.label || b.querySelector('b').textContent;
    b.classList.add('sure');
    b.querySelector('b').textContent = 'Click again';
    setTimeout(() => { b.classList.remove('sure'); b.querySelector('b').textContent = b.dataset.label; }, 3000);
    return;
  }
  b.animate([{ transform: 'scale(.94)' }, { transform: 'scale(1)' }], { duration: 300, easing: 'cubic-bezier(.32,1.42,.48,1)' });
  collapse();
  hd.powerAction(act);
}));

const TOOL_ICON = { done: 'check', failed: 'x', running: '', waiting: '' };
let agDoneTimer = null;
function renderActivity(a) {
  const has = !!(a && a.steps);
  if (!has) { if (ui.agent) { ui.agent = null; render(); } return; }
  const working = a.active && a.status === 'working' && !a.stale;
  const last = a.steps[a.steps.length - 1];
  $('#agTool').textContent = working ? (last ? last.tool : 'Thinking') : 'Done';
  $('#agLabel').textContent = working ? (last ? last.label : a.project) : a.project;
  island.classList.toggle('ag-done', !working);
  clearTimeout(agDoneTimer);
  const show = working || (a.active && a.status === 'done' && Date.now() - a.updated < 8000);
  if (!working && show) agDoneTimer = setTimeout(() => { ui.agent = null; render(); }, 8000 - (Date.now() - a.updated));
  const next = show ? a.started : null;
  if (next !== ui.agent) { ui.agent = next; render(); }
  $('#agProject').textContent = a.project;
  $('#agStatus').textContent = working ? 'Working…' : a.status === 'done' ? 'Done' : 'Paused';
  $('#agStatus').className = working ? 'busy' : a.status === 'done' ? 'ok' : '';
  const doneN = a.steps.filter((s) => s.status === 'done').length;
  $('#agCount').textContent = a.steps.length ? `${doneN}/${a.steps.length}` : '';
  $('#agSteps').innerHTML = a.steps.map((s) => `<li class="${s.status}"><i>${s.status === 'running' ? '<span class="ag-ring"></span>' : Icon(TOOL_ICON[s.status] || 'check')}</i><b>${esc(s.tool)}</b><span>${esc(s.label)}</span></li>`).join('')
    + (a.status === 'done' ? `<li class="done final"><i>${Icon('check')}</i><b>Done</b><span>${esc(a.result || '')}</span></li>` : '');
  const main = $('#agMain');
  if (a.status === 'done' && a.bash) {
    main.classList.add('term');
    $('#agFile').textContent = 'Terminal';
    $('#agPath').textContent = '';
    $('#agCode').innerHTML = `<span class="ag-p">$</span> ${esc(a.bash.cmd)}\n` + a.bash.out.map((l) => `<span class="${/pass|ok|success|✓/i.test(l) ? 'ag-ok' : /fail|error/i.test(l) ? 'ag-bad' : ''}">${esc(l)}</span>`).join('\n');
  } else if (a.diff) {
    main.classList.remove('term');
    $('#agFile').textContent = a.diff.file;
    $('#agPath').textContent = a.diff.path.replace(/\\/g, '/').split('/').slice(-3, -1).join('/');
    $('#agCode').innerHTML = a.diff.lines.map((l) => `<span class="ag-l ${l.t === '-' ? 'del' : 'add'}"><em>${l.t}</em>${esc(l.s) || ' '}</span>`).join('');
  } else {
    main.classList.remove('term');
    $('#agFile').textContent = 'No edits yet';
    $('#agPath').textContent = '';
    $('#agCode').textContent = '';
  }
}

/* Claude Code permission requests */
let askShown = '';
function renderAsks(list) {
  const before = ui.asks.length;
  ui.asks = Array.isArray(list) ? list : [];
  const a = ui.asks[0];
  $('#askBar').hidden = !a;
  if (a) {
    $('#askTitle').textContent = 'Claude Code wants to use ' + a.tool;
    $('#askMeta').textContent = a.project;
    $('#askIc').innerHTML = Icon(/^(Bash|PowerShell)$/.test(a.tool) ? 'terminal' : /Edit|Write/.test(a.tool) ? 'edit' : /^Web/.test(a.tool) ? 'globe' : 'claude');
    $('#askMeta').title = a.cwd;
    $('#askDetail').textContent = a.detail;
    $('#askCount').textContent = ui.asks.length > 1 ? `1 of ${ui.asks.length}` : '';
    if (a.id !== askShown) {
      askShown = a.id;
      $('#askDetail').scrollTop = 0;
      $('#askHint').textContent = '';
      // A click meant for something else must not answer a new question.
      const buttons = document.querySelectorAll('.ask-acts button');
      buttons.forEach((b) => (b.disabled = true));
      setTimeout(() => { if (askShown === a.id) lockUnread(); }, 500);
    }
  } else askShown = '';
  if (ui.asks.length > before) sound('chime', true);
  refit();
  render();
}
/** Allow stays off until a long request has been scrolled to its end. */
function lockUnread() {
  const d = $('#askDetail');
  const read = d.scrollTop + d.clientHeight >= d.scrollHeight - 4;
  document.querySelectorAll('.ask-acts button').forEach((b) => (b.disabled = false));
  if (!read && askShown !== lockUnread.done) { $('#askAllow').disabled = true; $('#askHint').textContent = 'Scroll to the end first'; }
  else { lockUnread.done = askShown; $('#askHint').textContent = ''; }
}
$('#askDetail').addEventListener('scroll', () => { if (!$('#askDeny').disabled) lockUnread(); });
for (const [id, answer] of Object.entries({ askAllow: 'allow', askDeny: 'deny', askTerminal: '' })) {
  $('#' + id).addEventListener('click', (e) => {
    e.stopPropagation();
    const a = ui.asks[0];
    if (!a || a.id !== askShown) return;
    hd.approvalAnswer({ id: a.id, answer });
    renderAsks(ui.asks.slice(1));
  });
}
$('#askBar').addEventListener('click', (e) => { e.stopPropagation(); collapse(); });
hd.onApprovals(renderAsks);
hd.approvals().then(renderAsks);

function renderQuota(q) {
  $('#ihQuota').innerHTML = Quota.rings(q);
}
hd.onQuota(renderQuota);
hd.quota().then(renderQuota);

function esc(s) { return String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]); }
hd.onActivity(renderActivity);
hd.activity().then(renderActivity);

function hideTools(){
  $('#toolRow').hidden=true;$('#moreTools').setAttribute('aria-expanded','false');
}
$('#askNow').innerHTML=Icon('sparkle');
$('#askNow').onclick=()=>switchTab('assistant');
$('#moreTools').innerHTML=Icon('settings');
$('#moreTools').onclick=()=>{
  closeTabEditor();
  $('#toolRow').hidden=!$('#toolRow').hidden;
  $('#moreTools').setAttribute('aria-expanded',String(!$('#toolRow').hidden));refit();
};
for(const [id,text] of Object.entries({btnMic:'Voice',quickWheel:'Quick Wheel',btnAwake:'Keep awake',btnSound:'Sounds',btnMenu:'Settings'})){
  const b=$('#'+id);b.dataset.label=text;
}
$('#nextTask').onclick=()=>switchTab('tasks');
$('.widget-time').onclick=()=>switchTab('focus');
$('.widget-song').onclick=()=>switchTab('music');
$('#focusTrack').onclick=e=>{e.stopPropagation();open('music')};
function widgetPair(pair){
 const allowed=['clock','weather','tasks','music','focus'];
 return Array.isArray(pair)&&pair.length===2&&pair[0]!==pair[1]&&pair.every(v=>allowed.includes(v)) ? pair : ['clock','weather'];
}
function pickWidgets(pair){
 const selects=[...document.querySelectorAll('#widgetsPick select')];
 const values=widgetPair(pair);
 selects.forEach((s,i)=>{
  s.replaceChildren();
  for(const [id,label] of Object.entries({clock:'Clock & agenda',weather:'Weather',tasks:'Tasks',music:'Music',focus:'Focus'}))s.add(new Option(label,id));
  s.value=values[i];
  s.onchange=()=>{if(s.value===selects[1-i].value)selects[1-i].value=values[i];values[0]=selects[0].value;values[1]=selects[1].value};
 });
}
function layoutHome(pair){
 const ids=widgetPair(pair);
 for(const card of document.querySelectorAll('[data-widget]')){
  const i=ids.indexOf(card.dataset.widget);
  card.hidden=i<0;card.style.order=i;
 }
}
layoutHome();
function glanceWeather(w){$('#glanceSky').textContent=w&&w.temp!=null?[w.place,w.temp+w.unit,w.text].join(' · '):'Set your city in Weather'}
hd.onWeather(glanceWeather);hd.weather().then(glanceWeather);

function showShelfReturn(){
 const from=tab,wasOpen=ui.open;
 if(from==='shelf'&&wasOpen)return;
 open('shelf');
 const bar=$('#shelfReturn');bar.hidden=false;
 bar.querySelector('button').onclick=()=>{bar.hidden=true;switchTab(from==='palette'?prevTab:from);if(!wasOpen)collapse()};
 refit();
}

$('#audioMuted').innerHTML=Icon('mute');
$('#audioMuted').onclick=()=>hd.toggleMute();
$('#micActive').innerHTML=Icon('mic');
$('#micActive').onclick=()=>hd.openMenu('live');
window.__TAURI__.event.listen('plus:status',e=>{
  $('#micActive').hidden=!e.payload?.mic;
});

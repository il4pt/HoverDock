const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];

let state = { commands: [], settings: {} };

$$('[data-ic]').forEach((el) => el.insertAdjacentHTML('afterbegin', Icon(el.dataset.ic)));


$('#tbMin').onclick = () => hd.minimize();
$('#tbClose').onclick = () => hd.hide();

Widgets.media($('#homeMedia'));
Widgets.monitor($('#homeHw'));
Modules.weather($('#homeWeather'));
const procs = Widgets.processes($('#bigProcs'));
const pageSetup = new Map([
  ['music', () => { Widgets.media($('#bigPlayer'), { big: true }); $('#bigPlayer').classList.add('big'); }],
  ['system', () => Widgets.monitor($('#bigHw'), { big: true })],
  ['tasks', () => Modules.tasks($('#bigTasks'), { onFocus: () => go('focus') })],
  ['focus', () => Modules.focus($('#bigFocus'))],
  ['clipboard', () => Modules.clipboard($('#bigClip'))],
  ['shelf', () => Modules.shelf($('#bigShelf'))],
  ['launcher', () => Modules.launcher($('#bigApps'), { commands: false })],
  ['wallpaper', () => Modules.wallpapers($('#bigWalls'))]
]);
const claude = Modules.claudeUsage($('#claudeUsage'));
const ports = Modules.ports($('#bigPorts'));

let page = 'home';
const GROUPS = {
  home: { title: 'Home', icon: 'home', pages: ['home'] },
  music: { title: 'Music', icon: 'music', pages: ['music'] },
  plan: { title: 'Productivity', icon: 'list', pages: ['tasks','focus'] },
  workspace: { title: 'Workspace', icon: 'inbox', pages: ['studio','shelf','clipboard','launcher','clips'] },
  system: { title: 'System', icon: 'cpu', pages: ['live','system','processes','performance','optimize'] },
  tools: { title: 'Assistants', icon: 'mic', pages: ['voice','dev'] },
  style: { title: 'Appearance', icon: 'palette', pages: ['theme','rings','wallpaper','taskbar'] },
  settings: { title: 'Settings', icon: 'settings', pages: ['settings','about'] }
};
if (hd.platform !== 'win32') {
  for (const g of Object.values(GROUPS)) g.pages = g.pages.filter((p) => !['performance', 'taskbar', 'clips'].includes(p));
  document.documentElement.classList.add('not-win', 'os-' + hd.platform);
  // These settings drive Windows-only code.
  const unused = ['micWatch', 'followDisplay', 'dropPocket', 'mouseWheelKey', 'nativeCompact', 'gameEco', 'autoUpdate', 'focusProgress', 'brightnessHud'];
  if (hd.platform !== 'darwin') unused.push('capsIndicator', 'btWatch', 'powerAlerts');
  for (const k of unused) document.querySelectorAll(`[data-key="${k}"]`).forEach((i) => {
    const row = i.closest('.set'), box = row.parentElement;
    row.remove();
    if (!box.children.length) box.remove();
  });
  for (const id of ['gpuOn', 'gpuRestartRow']) { const n = document.getElementById(id); (n.closest('.set') || n).remove(); n.hidden = true; document.body.append(n); }
  for (const id of ['opTrim', 'opStartup']) { const n = document.getElementById(id); if (id === 'opStartup') n.previousElementSibling.hidden = true; n.hidden = true; }
}
const groupOf = (p) => Object.keys(GROUPS).find((g) => GROUPS[g].pages.includes(p)) || 'home';
const lastPage = {};
const list = $('#railPages');
const search = $('#sideSearch');
const groups = new Map();
const pageButtons = new Map();
let folded = false;
for (const [id, g] of Object.entries(GROUPS)) {
  const block = document.createElement('div');
  block.className = 'rail-group';
  const button = document.createElement('button');
  button.className = 'rail-item';
  button.title = g.title;
  button.innerHTML = Icon(g.icon) + '<b>' + g.title + '</b>';
  const children = document.createElement('div');
  children.className = 'rail-children';
  for (const name of g.pages) {
    const link = document.querySelector('.nav[data-page="' + name + '"]');
    const label = link.textContent.trim();
    link.className = 'rail-link';
    link.dataset.title = label;
    link.onclick = () => go(name);
    children.append(link);
    pageButtons.set(name, link);
  }
  if (g.pages.length > 1) button.insertAdjacentHTML('beforeend', '<i>' + Icon('right') + '</i>');
  button.onclick = () => {
    if (mini && g.pages.length > 1) { setMini(false); go(lastPage[id] || g.pages[0]); return; }
    if (id === groupOf(page) && !search.value && g.pages.length > 1) {
      folded = !folded;
      showGroup(id);
    } else go(lastPage[id] || g.pages[0]);
  };
  block.append(button,children);
  list.append(block);
  groups.set(id,{block,button,children});
}
$('#subnav').remove();
function showGroup(g) {
  document.body.dataset.group = g;
  $('#sideTitle').textContent = GROUPS[g].title;
  $('#spineLabel').textContent = GROUPS[g].title;
  const query = search.value.trim().toLowerCase();
  let matches = 0;
  for (const [id,{button,block,children}] of groups) {
    const group = GROUPS[id];
    const active = id === g;
    const match = (group.title + ' ' + t(group.title)).toLowerCase().includes(query);
    let found = false;
    for (const name of group.pages) {
      const link = pageButtons.get(name);
      link.hidden = !match && !(link.dataset.title + ' ' + t(link.dataset.title)).toLowerCase().includes(query);
      link.classList.toggle('active',name === page);
      if (!link.hidden) found = true;
    }
    block.hidden = !found;
    if (found) matches++;
    const expanded = group.pages.length > 1 && (query ? found : active && !folded);
    children.hidden = !expanded;
    button.classList.toggle('on',active);
    if (group.pages.length > 1) button.setAttribute('aria-expanded',String(expanded && !mini));
    button.setAttribute('aria-label', group.title);
  }
  list.classList.toggle('no-results',!matches);
}
function go(p, opts = {}) {
  const [name, anchor] = String(p).split(':');
  if (!pageButtons.has(name) || !$(`.page[data-page="${name}"]`)) return;
  if (pageSetup.has(name)) {
    pageSetup.get(name)();
    pageSetup.delete(name);
  }
  page = name;
  const g = groupOf(name);
  lastPage[g] = name;
  search.value = '';
  folded = false;
  showGroup(g);
  $$('.page').forEach((x) => x.classList.toggle('active', x.dataset.page === name));
  const target = pageButtons.get(name);
  const group = groups.get(g);
  if (target && group) requestAnimationFrame(() => {
    const item = target.offsetHeight ? target : group.button;
    const bounds = item.getBoundingClientRect(), viewport = list.getBoundingClientRect();
    if (bounds.bottom > viewport.bottom) list.scrollTop += bounds.bottom - viewport.bottom + 6;
    else if (bounds.top < viewport.top) list.scrollTop -= viewport.top - bounds.top + 6;
  });
  syncLive();
  window.Plus?.open(name);
  if (PAGE_OPEN[name]) PAGE_OPEN[name]();
  if (anchor === 'weather') setTimeout(() => { $('#weatherSec').scrollIntoView({ behavior: 'smooth' }); $('#wxQuery').focus(); }, 200);
  else if (!opts.keepScroll) $('main').scrollTop = 0;
}
search.addEventListener('input', () => showGroup(groupOf(page)));
search.addEventListener('keydown', e => {
  if (e.key === 'Escape') { search.value = ''; showGroup(groupOf(page)); search.blur(); }
  if (e.key === 'Enter') {
    const first = [...pageButtons.values()].find(link => !link.hidden);
    if (first) { go(first.dataset.page); search.blur(); }
  }
});
function focusSearch() {
  if (mini) setMini(false);
  search.focus();
  search.select();
}
$('.rail-search').addEventListener('click', () => { if (mini) focusSearch(); });
document.addEventListener('keydown', e => {
  if (!e.defaultPrevented && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k' && !$('.modal.show')) {
    e.preventDefault(); focusSearch();
  }
});
$('#railFocus').onclick = () => go('focus');
$('#railAbout').onclick = () => go('about');
let firstPage = null;
hd.onMenuGo((p) => { firstPage = p; go(p); });
requestAnimationFrame(() => go(firstPage || 'home'));
let liveClaude = false;
function syncLive() {
  const visible = document.visibilityState === 'visible';
  procs[page === 'processes' && visible ? 'start' : 'stop']();
  const wantClaude = page === 'dev' && visible;
  if (wantClaude !== liveClaude) { liveClaude = wantClaude; claude[wantClaude ? 'start' : 'stop'](); }
  if (page === 'dev' && visible) { ports.start(); renderNotify(); } else ports.stop();
  syncPowerPage();
}
document.addEventListener('visibilitychange', syncLive);

$('#openIsland').onclick = () => hd.openIsland(true);
$('#openPalette').onclick = () => hd.openIsland({ palette: true });
$('#homeAllTasks').onclick = () => go('tasks');
$('#fmOpen').onclick = () => go('focus');
let focusState = null;
$('#fmStart').onclick = async () => {
  if (!focusState || focusState.mode === 'idle') await hd.focusStart({ mode: 'pomodoro' });
  else if (focusState.running) await hd.focusPause();
  else await hd.focusResume();
};
function renderFocusMini(f) {
  focusState = f;
  const active = f && f.mode !== 'idle';
  const ms = !active ? (f?.cfg?.work || 25) * 60000 : f.mode === 'stopwatch' ? f.elapsed : f.remaining;
  const s = Math.round(ms / 1000);
  $('#fmTime').textContent = `${String(Math.floor(s / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
  $('#railTime').textContent = $('#fmTime').textContent;
  $('#railFocus').classList.toggle('active', !!active);
  $('#fmSub').textContent = !active ? `${f?.today?.minutes || 0} min focused today` : (f.taskTitle || (f.phase === 'work' ? 'Focusing' : 'On a break')) + (f.running ? '' : ' · paused');
  $('#fmStart').innerHTML = Icon(active && f.running ? 'pause' : 'play') + (active ? (f.running ? 'Pause' : 'Resume') : 'Start');
  $('#homeFocus').classList.toggle('running', !!(active && f.running));
}
hd.onFocus(renderFocusMini);
hd.focus().then(renderFocusMini);

function renderHomeTasks(d) {
  const t = new Date();
  const key = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`;
  const open = d.tasks.filter((x) => x.status !== 'done');
  const due = open.filter((x) => x.due && x.due <= key).length;
  $('#navTasks').textContent = due || '';
  const list = open.sort((a, b) => (a.due || '9999').localeCompare(b.due || '9999') || b.priority - a.priority).slice(0, 4);
  const box = $('#homeTasks');
  box.innerHTML = list.length ? '' : '<div class="empty">No open tasks.</div>';
  list.forEach((x) => {
    const row = document.createElement('div');
    row.className = 'ht-row';
    row.innerHTML = `<i style="background:${x.priority ? Modules.PRIO[x.priority].color : 'var(--accent)'}"></i><span></span><small>${x.due ? Modules.dueLabel(x.due) : ''}</small>`;
    row.querySelector('span').textContent = x.title;
    row.onclick = () => go('tasks');
    box.appendChild(row);
  });
}
hd.onTasks(renderHomeTasks);
hd.tasks().then(renderHomeTasks);
hd.onShelf((items) => ($('#navShelf').textContent = items.length || ''));
hd.shelf().then((items) => ($('#navShelf').textContent = items.length || ''));

hd.onNotify((n) => {
  if (n.quiet && n.kind !== 'done') return;
  const log = $('#log');
  log.querySelector('.empty')?.remove();
  const row = document.createElement('div');
  row.className = 'log-item';
  row.toggleAttribute('data-raw', !!n.raw);
  row.innerHTML = '<i></i><b></b><span></span><time></time>';
  row.querySelector('i').className = n.kind;
  row.querySelector('b').textContent = n.title;
  row.querySelector('span').textContent = '— ' + n.text;
  row.querySelector('time').textContent = new Date(n.at).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });
  log.prepend(row);
  while (log.children.length > 5) log.lastChild.remove();
});

function renderVol(v) {
  if (!Number.isFinite(v?.v)) return;
  $('#sysVol').value = v.v;
  $('#sysVol').style.setProperty('--played',(v.muted ? 0 : v.v)+'%');
  $('#sysVolLabel').textContent = v.muted ? 'Muted' : v.v + '%';
  $('#sysMute').innerHTML = Icon(v.muted ? 'mute' : 'volume');
  $('#sysMute').classList.toggle('on', v.muted);
}
hd.onVolume(renderVol);
hd.getVolume().then(renderVol);
$('#lyricsSettings').onclick = () => {
  go('live');
  const field = $('[data-key="liveLyrics"]');
  field.scrollIntoView({block:'center'});field.focus({preventScroll:true});
};
$('#sysVol').addEventListener('input', (e) => { e.target.style.setProperty('--played', e.target.value+'%'); hd.setVolume(Number(e.target.value) / 100); });
$('#sysMute').onclick = () => hd.toggleMute();

$$('[data-f]').forEach((el) => el.addEventListener(el.type === 'checkbox' ? 'change' : 'change', () => {
  const f = { ...(state.settings.focus || {}) };
  f[el.dataset.f] = el.type === 'checkbox' ? el.checked : Math.max(Number(el.min) || 1, Math.min(Number(el.max) || 999, Number(el.value) || 1));
  hd.saveSettings({ focus: f });
}));
function fillFocusCfg() {
  const f = state.settings.focus || {};
  $$('[data-f]').forEach((el) => {
    if (document.activeElement === el) return;
    if (el.type === 'checkbox') el.checked = f[el.dataset.f] !== false;
    else el.value = f[el.dataset.f] ?? '';
  });
}

$('#openTaskmgr').onclick = () => hd.openApp('taskmgr');
hd.onStats((s) => {
  const d = Math.floor(s.uptime / 86400), h = Math.floor((s.uptime % 86400) / 3600), m = Math.floor((s.uptime % 3600) / 60);
  $('#sysUptime').textContent = `${hd.platform === 'darwin' ? 'Mac' : 'PC'} up for ${d ? d + 'd ' : ''}${h}h ${m}m`;
});

const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
const FAN_APPS = [
  { re: /armoury crate/i, name: 'Armoury Crate', maker: /asus/i, url: 'https://www.asus.com/supportonly/armoury%20crate/helpdesk_knowledge/' },
  { re: /fan ?xpert|ai suite/i, name: 'Fan Xpert (AI Suite)', maker: /asus/i },
  { re: /lenovo vantage|legion/i, name: 'Lenovo Vantage', maker: /lenovo/i, url: 'https://www.lenovo.com/us/en/software/vantage' },
  { re: /msi center|dragon center/i, name: 'MSI Center', maker: /micro-star|msi/i, url: 'https://www.msi.com/Landing/MSI-Center' },
  { re: /gigabyte control center|aorus/i, name: 'Gigabyte Control Center', maker: /gigabyte/i, url: 'https://www.gigabyte.com/Support/Consumer/Download' },
  { re: /alienware command center|dell power manager|dell optimizer/i, name: 'Alienware / Dell Power Manager', maker: /dell|alienware/i },
  { re: /omen gaming hub|omen command center/i, name: 'OMEN Gaming Hub', maker: /hp|hewlett/i },
  { re: /nitrosense|predatorsense/i, name: 'NitroSense / PredatorSense', maker: /acer/i },
  { re: /\bicue\b/i, name: 'Corsair iCUE' },
  { re: /nzxt cam/i, name: 'NZXT CAM' },
  { re: /^fan ?control/i, name: 'FanControl' },
  { re: /afterburner/i, name: 'MSI Afterburner', gpu: true },
  { re: /argus monitor/i, name: 'Argus Monitor' }
];
const PW_STEPS = { plan: 'switched to the Balanced plan', cpu: 'CPU cooling and clocks', overlay: 'Windows power mode', asus: 'ASUS fan profile', lenovo: 'Lenovo fan profile' };
let pwState = null, pwSensorTimer = null, pwFanApps = null;
function renderPower(v) {
  pwState = v;
  const i = v && v.info;
  $('#pwModes').classList.toggle('busy', !!(v && v.busy));
  $$('.pw-mode').forEach((b) => {
    b.classList.toggle('on', !!v && v.mode === b.dataset.mode);
    b.classList.toggle('auto', !!(v && v.auto));
  });
  $('#pwAuto').checked = !!(v && v.auto);
  $('#pwAutoTxt').textContent = v && v.auto && v.autoReason
    ? `On. ${v.autoReason}, so ${v.mode} is active.`
    : 'Silent on battery, Balanced when plugged in, Performance while a game runs full screen.';
  if (!i) return;
  const kind = i.laptop ? 'Laptop' : 'Desktop';
  $('#pwSub').textContent = `Profiles tuned for your ${i.maker} ${kind.toLowerCase()}: quieter fans when you work, full speed when you play.`;
  const vendor = i.vendor ? `<div class="pw-chip ok">${Icon('check')}${i.vendor.kind === 'asus' ? 'ASUS' : 'Lenovo'} fan control found. Profiles also switch the laptop's own fan mode</div>` : '';
  $('#pwDevice').innerHTML = `
    <div class="pw-dev-h"><span class="pw-dev-ic">${Icon(i.laptop ? 'monitor' : 'cpu')}</span><div><b>${esc(i.maker)} ${esc(i.model)}</b><span>${kind}${i.battery != null ? ` · battery ${i.battery}%${i.onBattery ? ' (on battery)' : ''}` : ''}</span></div></div>
    <div class="pw-specs">
      <div><small>Processor</small><b>${esc(i.cpu)}</b><span>${i.cores} cores · ${i.threads} threads</span></div>
      <div><small>Graphics</small><b>${(i.gpus || []).map(esc).join('<br>') || '—'}</b></div>
      <div><small>Power plan</small><b>${esc(i.plan || '—')}</b><span>${v.mode === 'custom' ? 'Custom settings' : ''}</span></div>
    </div>${vendor}`;
  renderFanApps(i);
}
async function renderFanApps(i) {
  if (!pwFanApps) {
    const list = await hd.appsInstalled();
    pwFanApps = FAN_APPS.map((f) => ({ ...f, app: list.find((a) => f.re.test(a.name)) })).filter((f) => f.app);
  }
  const box = $('#pwVendor');
  const nvidia = (i.gpus || []).some((g) => /nvidia|geforce|rtx|gtx/i.test(g));
  const suggest = FAN_APPS.filter((f) => f.maker && f.maker.test(i.maker) && f.url && !pwFanApps.some((x) => x.name === f.name));
  box.innerHTML = `
    <p class="pw-note">${i.laptop && i.vendor
      ? 'Your laptop\'s fan mode follows the profile above. For custom fan curves use the maker\'s app:'
      : 'Windows has no standard way to set fan speeds on ' + (i.laptop ? 'this laptop' : 'desktop motherboards') + '. The profiles above change how hard the CPU is pushed, and the fans follow. For your own fan curves, use one of these:'}</p>
    <div class="pw-apps"></div>`;
  const apps = box.querySelector('.pw-apps');
  for (const f of pwFanApps) {
    const b = document.createElement('button');
    b.className = 'pw-app';
    b.innerHTML = `${f.app.icon ? `<img src="${f.app.icon}" alt="">` : Icon('fan')}<span><b>${esc(f.app.name)}</b><small>Installed · open</small></span>`;
    b.onclick = () => hd.appOpenInstalled(f.app.target);
    apps.appendChild(b);
  }
  for (const f of suggest) {
    const b = document.createElement('button');
    b.className = 'pw-app get';
    b.innerHTML = `${Icon('download')}<span><b>${esc(f.name)}</b><small>Made for ${esc(i.maker)} PCs · get it</small></span>`;
    b.onclick = () => hd.openUrl(f.url);
    apps.appendChild(b);
  }
  if (!pwFanApps.some((f) => /fancontrol/i.test(f.name))) {
    const b = document.createElement('button');
    b.className = 'pw-app get';
    b.innerHTML = `${Icon('download')}<span><b>FanControl</b><small>Free & open source · works with most PCs</small></span>`;
    b.onclick = () => hd.openUrl('https://getfancontrol.com/');
    apps.appendChild(b);
  }
  if (nvidia && !pwFanApps.some((f) => f.gpu)) {
    const b = document.createElement('button');
    b.className = 'pw-app get';
    b.innerHTML = `${Icon('download')}<span><b>MSI Afterburner</b><small>Graphics card fan curve · free</small></span>`;
    b.onclick = () => hd.openUrl('https://www.msi.com/Landing/afterburner/graphics-cards');
    apps.appendChild(b);
  }
}
function renderSensors(s) {
  const g = s && s.gpu && s.gpu[0];
  const cpu = lastStats ? Math.round(lastStats.cpu) : null;
  const tile = (ic, label, val, unit, pct, hot) => `<div class="pw-sensor ${hot ? 'hot' : ''}"><span class="pw-s-ic">${Icon(ic)}</span><small>${label}</small><b>${val ?? '—'}<em>${val != null ? unit : ''}</em></b><i style="--p:${Math.max(0, Math.min(100, pct || 0))}%"></i></div>`;
  $('#pwSensors').innerHTML = `
    <div class="h3"><span>${Icon('thermo')}</span>Live${g ? ` <small>${esc(g.name)}</small>` : ''}</div>
    <div class="pw-sgrid">
      ${tile('cpu', 'CPU load', cpu, '%', cpu)}
      ${g ? tile('thermo', 'GPU temp', g.temp, '°C', g.temp, g.temp >= 80) : ''}
      ${g ? tile('fan', 'GPU fan', g.fan, '%', g.fan) : ''}
      ${g ? tile('zap', 'GPU power', g.power != null ? Math.round(g.power) : null, ' W', g.power / 4) : ''}
      ${g ? '' : '<p class="pw-note">Temperature and fan readings appear here for NVIDIA graphics cards.</p>'}
    </div>`;
}
let lastStats = null;
hd.onStats((s) => (lastStats = s));
function syncPowerPage() {
  const on = page === 'performance' && document.visibilityState === 'visible';
  if (on && !pwSensorTimer) {
    const tick = () => hd.powerSensors().then(renderSensors);
    tick();
    pwSensorTimer = setInterval(tick, 2000);
    hd.power().then(renderPower);
  } else if (!on && pwSensorTimer) {
    clearInterval(pwSensorTimer);
    pwSensorTimer = null;
  }
}
hd.onPower(renderPower);
$$('.pw-mode').forEach((b) => (b.onclick = async () => {
  if (pwState && pwState.busy) return;
  b.classList.add('pending');
  await hd.powerApply(b.dataset.mode);
  b.classList.remove('pending');
}));
$('#pwAuto').onchange = (e) => hd.powerAuto(e.target.checked);
$('#pwDefault').onclick = () => hd.powerApply('default');
$('#pwRefresh').onclick = () => { pwFanApps = null; hd.powerRefresh(); };

const MAC_KEYS = hd.platform === 'darwin' ? { Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Super: '⌘' } : {};
const keysHtml = (acc) => (acc ? acc.split('+').map((k) => `<kbd>${esc(MAC_KEYS[k] || k)}</kbd>`).join('') : '<em>no shortcut</em>');
const fmtDur = (s) => { s = Math.round(s || 0); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
const fmtMB = (b) => (b >= 1073741824 ? (b / 1073741824).toFixed(2) + ' GB' : (b / 1048576).toFixed(1) + ' MB');
let recState = null, recTimer = null, clipList = [], micsLoaded = false;
function renderRec(r) {
  recState = r;
  const c = r.settings;
  $('#rcReplayOn').checked = !!r.replay;
  $('#rcReplay').classList.toggle('on', !!r.replay && r.running);
  $('#rcReplayTxt').textContent = !r.available ? 'Recorder component missing' : r.replay ? (r.running ? `On · ${r.encoder || ''}${r.audio && r.audio !== 'none' ? ' · ' + r.audio + ' audio' : ''}` : 'Starting…') : 'Off';
  $('#rcSecs').textContent = c.replaySeconds >= 60 ? `${c.replaySeconds / 60} minute${c.replaySeconds > 60 ? 's' : ''}` : `${c.replaySeconds} seconds`;
  $('#rcClipKeys').innerHTML = keysHtml(c.hotkeyClip);
  $('#rcRecKeys').innerHTML = keysHtml(c.hotkeyRecord);
  $('#rcClipBtn').disabled = !r.replay || !r.running || r.busy;
  const rec = !!r.recording;
  $('#rcRecord').classList.toggle('live', rec);
  $('#rcRecBtn').classList.toggle('stop', rec);
  $('#rcRecBtn').disabled = r.busy || !r.available;
  $('#rcRecBtn span').textContent = rec ? 'Stop & save' : r.busy ? 'Saving…' : 'Start recording';
  $('#navRec').textContent = rec ? 'REC' : '';
  clearInterval(recTimer);
  const tickRec = () => ($('#rcRecTxt').textContent = rec ? `Recording · ${fmtDur((Date.now() - r.recording.at) / 1000)}` : r.busy ? 'Saving…' : 'Ready');
  tickRec();
  if (rec) recTimer = setInterval(tickRec, 1000);
  $('#rcStatus').textContent = r.error ? r.error : '';
  $$('#rcLen button').forEach((b) => b.classList.toggle('on', Number(b.dataset.v) === c.replaySeconds));
  $$('#rcFps button').forEach((b) => b.classList.toggle('on', Number(b.dataset.v) === c.fps));
  $$('#rcQuality button').forEach((b) => b.classList.toggle('on', b.dataset.v === c.quality));
  $('#rcEncTxt').textContent = r.encoder ? `Encoded with ${r.encoder}` : 'Encoded on your graphics card when possible, so games keep their frame rate';
  $('#rcSys').checked = !!c.systemAudio;
  $('#rcCursor').checked = !!c.cursor;
  $('#rcHkClip').innerHTML = keysHtml(c.hotkeyClip);
  $('#rcHkRec').innerHTML = keysHtml(c.hotkeyRecord);
  $('#rcFolderTxt').textContent = r.folder;
  if (!micsLoaded) {
    micsLoaded = true;
    hd.recMics().then((mics) => {
      const sel = $('#rcMic');
      for (const m of mics) { const o = document.createElement('option'); o.value = m.id; o.textContent = m.name; sel.appendChild(o); }
      sel.value = recState.settings.mic || '';
    });
  } else $('#rcMic').value = c.mic || '';
}
function renderClips(list) {
  clipList = list;
  const grid = $('#rcGrid');
  $('#rcCount').textContent = list.length ? `${list.length} · ${fmtMB(list.reduce((a, c) => a + c.size, 0))}` : '';
  grid.innerHTML = '';
  if (!list.length) {
    grid.innerHTML = `<div class="rc-empty">${Icon('film')}<b>No clips yet</b><span>Turn on Instant Replay and press ${keysHtml(recState ? recState.settings.hotkeyClip : 'Alt+F10')} after something cool happens.</span></div>`;
    return;
  }
  list.forEach((c, i) => {
    const d = new Date(c.created);
    const card = document.createElement('div');
    card.className = 'rc-clip';
    card.style.setProperty('--i', Math.min(i, 12));
    card.draggable = true;
    card.innerHTML = `
      <div class="rc-thumb">${c.thumbUrl ? `<img src="${c.thumbUrl}" alt="">` : ''}<video muted loop preload="none"></video>
        <span class="rc-dur">${fmtDur(c.duration)}</span><span class="rc-kind ${c.kind}">${c.kind === 'clip' ? 'Clip' : 'Recording'}</span>
        <button class="rc-play" title="Play">${Icon('play')}</button></div>
      <div class="rc-meta"><b title="${esc(c.name)}">${esc(c.name)}</b><span>${d.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' })} ${d.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })} · ${fmtMB(c.size)}${c.height ? ` · ${c.height}p` : ''}</span></div>
      <div class="rc-acts">
        <button data-a="copy" title="Copy, then paste into Discord, WhatsApp or a folder">${Icon('copy')}</button>
        <button data-a="qr" title="Send to phone (QR)">${Icon('qr')}</button>
        <button data-a="reveal" title="Show in folder">${Icon('folder')}</button>
        <button data-a="rename" title="Rename">${Icon('edit')}</button>
        <button data-a="delete" title="Delete (moves to Recycle Bin)">${Icon('trash')}</button>
      </div>`;
    const video = card.querySelector('video');
    let hoverT;
    card.querySelector('.rc-thumb').addEventListener('mouseenter', () => { hoverT = setTimeout(() => { if (!video.src) video.src = c.url; video.currentTime = 0; video.play().catch(() => {}); card.classList.add('previewing'); }, 350); });
    card.querySelector('.rc-thumb').addEventListener('mouseleave', () => { clearTimeout(hoverT); video.pause(); card.classList.remove('previewing'); });
    card.querySelector('.rc-thumb').addEventListener('click', () => openPlayer(c));
    card.addEventListener('dragstart', (e) => { e.preventDefault(); hd.recDrag(c.id); });
    card.querySelectorAll('[data-a]').forEach((b) => (b.onclick = (e) => { e.stopPropagation(); clipAct(c, b.dataset.a, card); }));
    grid.appendChild(card);
  });
}
async function clipAct(c, a, card) {
  if (a === 'qr') return showQr(c);
  if (a === 'delete') {
    if (!card || card.classList.contains('confirm')) { card && card.classList.add('gone'); setTimeout(() => hd.recAction(c.id, 'delete'), 200); return; }
    card.classList.add('confirm');
    card.querySelector('[data-a=delete]').title = 'Click again to delete';
    setTimeout(() => card.classList.remove('confirm'), 2500);
    return;
  }
  if (a === 'rename') {
    const b = card.querySelector('.rc-meta b');
    b.contentEditable = 'true';
    b.focus();
    document.getSelection().selectAllChildren(b);
    const finish = async (save) => {
      b.contentEditable = 'false';
      b.onblur = b.onkeydown = null;
      const name = b.textContent.trim();
      if (save && name && name !== c.name) {
        const r = await hd.recAction(c.id, 'rename', name);
        if (!r.ok) { b.textContent = c.name; if (r.error) alert(r.error); }
      } else b.textContent = c.name;
    };
    b.onkeydown = (e) => { if (e.key === 'Enter') { e.preventDefault(); finish(true); } if (e.key === 'Escape') finish(false); };
    b.onblur = () => finish(true);
    return;
  }
  if (a === 'copy') {
    const r = await hd.recAction(c.id, 'copy');
    if (card && r.ok) { card.classList.add('copied'); setTimeout(() => card.classList.remove('copied'), 1200); }
    return;
  }
  hd.recAction(c.id, a);
}
let playing = null;
document.body.appendChild($('#rcModal'));
function openPlayer(c) {
  playing = c;
  $('#rcVideo').src = c.url;
  $('#rcPName').textContent = c.name;
  $('#rcPMeta').textContent = `${fmtDur(c.duration)} · ${fmtMB(c.size)}${c.width ? ` · ${c.width}×${c.height}` : ''}`;
  $('#rcQr').classList.remove('show');
  $('#rcModal').classList.add('show');
  $('#rcVideo').play().catch(() => {});
}
function closePlayer() {
  $('#rcModal').classList.remove('show');
  $('#rcVideo').pause();
  $('#rcVideo').removeAttribute('src');
  $('#rcVideo').load();
  playing = null;
}
async function showQr(c) {
  if (!$('#rcModal').classList.contains('show')) openPlayer(c);
  $('#rcVideo').pause();
  const q = $('#rcQr');
  const r = await hd.recAction(c.id, 'qr');
  q.querySelector('img').src = r.qr || '';
  q.querySelector('b').textContent = r.error ? 'Could not share' : 'Scan with your phone';
  q.querySelector('p').textContent = r.error || `Your phone must be on the same Wi-Fi. The link works for ${r.minutes} minutes.`;
  q.classList.add('show');
}
$('#rcQr button').onclick = () => $('#rcQr').classList.remove('show');
$('#rcModal').addEventListener('click', (e) => { if (e.target.id === 'rcModal') closePlayer(); });
$$('.rc-pacts [data-a]').forEach((b) => (b.onclick = () => {
  if (!playing) return;
  if (b.dataset.a === 'close') return closePlayer();
  clipAct(playing, b.dataset.a, null);
}));
document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && $('#rcModal').classList.contains('show')) closePlayer(); });

$('#rcReplayOn').onchange = (e) => hd.recReplay(e.target.checked).then(renderRec);
$('#rcClipBtn').onclick = () => hd.recClip();
$('#rcRecBtn').onclick = () => hd.recRecord().then(renderRec);
$('#recFolderBtn').onclick = () => hd.recOpenFolder();
$('#rcFolderPick').onclick = () => hd.recPickFolder().then(renderRec);
const recSet = (patch) => hd.recSettings(patch).then((r) => {
  renderRec(r);
  if (r.failedHotkeys && r.failedHotkeys.length) alert(`${r.failedHotkeys.join(', ')} is already used by another app. Pick a different shortcut.`);
});
$$('#rcLen button').forEach((b) => (b.onclick = () => recSet({ replaySeconds: Number(b.dataset.v) })));
$$('#rcFps button').forEach((b) => (b.onclick = () => recSet({ fps: Number(b.dataset.v) })));
$$('#rcQuality button').forEach((b) => (b.onclick = () => recSet({ quality: b.dataset.v })));
$('#rcSys').onchange = (e) => recSet({ systemAudio: e.target.checked });
$('#rcCursor').onchange = (e) => recSet({ cursor: e.target.checked });
$('#rcMic').onchange = (e) => recSet({ mic: e.target.value });

$$('.hotkey[data-key]').forEach((btn) => (btn.onclick = () => captureKeys(btn, () => renderRec(recState), (keys) => recSet({ [btn.dataset.key]: keys }))));
hd.rec().then(renderRec);
hd.onRec(renderRec);
hd.recClips().then(renderClips);
hd.onRecClips(renderClips);

let vcState = null;
function renderVoice(v) {
  vcState = v;
  $('#vcKeyCmd').innerHTML = keysHtml(v.hotkey);
  $('#vcKeyDict').innerHTML = keysHtml(v.dictateHotkey);
  $('#vcHkCmd').innerHTML = keysHtml(v.hotkey);
  $('#vcHkDict').innerHTML = keysHtml(v.dictateHotkey);
  $('#vcOn').checked = !!v.enabled;
  $('#vcSpeak').checked = !!v.speak;
  $('#vcConvo').checked = !!v.conversation;
  const opts = [...(v.catVoices || []), { id: 'windows', name: hd.platform === 'darwin' ? 'macOS' : 'Windows' }];
  $('#vcVoice').innerHTML = opts.map((o) => `<button data-v="${o.id}" class="${(v.catVoice || 'sweet') === o.id ? 'on' : ''}">${esc(o.name)}</button>`).join('');
  $$('#vcVoice button').forEach((b) => (b.onclick = () => hd.voiceSettings({ catVoice: b.dataset.v }).then((r) => { renderVoice(r); hearVoice(); })));
  $('#vcVoiceTxt').textContent = v.catVoice === 'windows' ? `A voice installed on this ${hd.platform === 'darwin' ? 'Mac' : 'PC'}, pitched up a little`
    : v.aiVoice === false ? `Groq has no voice of its own, so a ${hd.platform === 'darwin' ? 'macOS' : 'Windows'} voice is used`
    : 'Made by your AI, so it sounds natural in any language';
  $('#navVoice').textContent = v.ready ? '' : 'Set up';
  const box = $('#vcProviders');
  box.innerHTML = '';
  for (const p of v.providers) {
    const active = v.provider === p.id && p.hasKey;
    const card = document.createElement('div');
    card.className = `vc-prov ${active ? 'on' : ''}`;
    card.innerHTML = `
      <div class="vc-ph"><b>${esc(p.name)}</b><span class="vc-tag ${p.free ? 'free' : ''}">${p.free ? 'Free' : 'Paid'}</span>${p.id === 'gemini' ? '<span class="vc-tag rec">Recommended</span>' : ''}${active ? `<span class="vc-on">${Icon('check')}In use</span>` : ''}</div>
      <div class="vc-ks">${p.hasKey ? `Key ${esc(p.key)}` : 'Not connected'}</div>
      <div class="vc-form"><input type="password" class="txt" placeholder="Paste your ${esc(p.name)} API key" spellcheck="false"><button class="btn sm primary">Save</button></div>
      <div class="vc-pa"><button class="link vc-get">Get a ${p.free ? 'free ' : ''}key ↗</button>${p.hasKey && !active ? '<button class="link vc-use">Use this</button>' : ''}${p.hasKey ? '<button class="link vc-del">Forget key</button>' : ''}<span class="vc-msg"></span></div>`;
    const input = card.querySelector('input'), msg = card.querySelector('.vc-msg');
    const save = async () => {
      const key = input.value.trim();
      if (!key) return;
      msg.textContent = 'Checking…';
      const r = await hd.voiceSetKey(p.id, key);
      if (r.error) { msg.textContent = r.error; msg.className = 'vc-msg bad'; } else { renderVoice(r); }
    };
    card.querySelector('.btn').onclick = save;
    input.onkeydown = (e) => { if (e.key === 'Enter') save(); };
    card.querySelector('.vc-get').onclick = () => hd.openUrl(p.keyUrl);
    const use = card.querySelector('.vc-use');
    if (use) use.onclick = () => hd.voiceSettings({ provider: p.id }).then(renderVoice);
    const del = card.querySelector('.vc-del');
    if (del) del.onclick = () => hd.voiceSetKey(p.id, '').then(renderVoice);
    box.appendChild(card);
  }
}
hd.voice().then(renderVoice);
hd.onVoice(renderVoice);
$('#vcOn').onchange = (e) => hd.voiceSettings({ enabled: e.target.checked }).then(renderVoice);
$('#vcSpeak').onchange = (e) => hd.voiceSettings({ speak: e.target.checked }).then(renderVoice);
$('#vcTry').onclick = () => hd.voiceListen('command');
$('#vcChat').onclick = () => hd.voiceListen('chat');
$('#vcConvo').onchange = (e) => hd.voiceSettings({ conversation: e.target.checked }).then(renderVoice);
$('#vcHear').innerHTML = Icon('volume');
$('#vcHear').onclick = () => hearVoice();
let hearing = null;
async function hearVoice() {
  const name = 'HoverDock';
  const text = `Hi, I'm ${name}. Want to talk for a bit?`;
  if (hearing) { hearing.pause(); hearing = null; }
  $('#vcHear').classList.add('busy');
  let bytes = null;
  if (!vcState || vcState.catVoice !== 'windows') { try { bytes = await hd.voiceSpeak(text); } catch {} }
  $('#vcHear').classList.remove('busy');
  if (bytes && bytes.byteLength > 100) {
    const url = URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }));
    hearing = new Audio(url);
    hearing.onended = () => URL.revokeObjectURL(url);
    hearing.play().catch(() => {});
    return;
  }
  const u = new SpeechSynthesisUtterance(text);
  const pick = speechSynthesis.getVoices().find((x) => x.name === (state.settings.voice || {}).voiceName);
  if (pick) { u.voice = pick; u.lang = pick.lang; }
  u.pitch = 1.45; u.rate = 1.05;
  speechSynthesis.cancel();
  speechSynthesis.speak(u);
}
$$('.hotkey[data-vkey]').forEach((btn) => (btn.onclick = () => captureKeys(btn, () => renderVoice(vcState), (keys) => hd.voiceSettings({ [btn.dataset.vkey]: keys }).then((r) => {
  renderVoice(r);
  if (r.failedHotkeys && r.failedHotkeys.length) alert(`${r.failedHotkeys.join(', ')} is already used by another app. Pick a different shortcut.`);
}))));


function renderUpdate(u) {
  if (!u) return;
  $$('.app-ver').forEach((e) => (e.textContent = u.version));
  const when = u.checkedAt ? new Date(u.checkedAt).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }) : '';
  const txt = {
    idle: 'Checks for new versions in the background',
    checking: 'Checking for updates…',
    none: u.error ? u.error : `You're up to date${when ? ` · checked at ${when}` : ''}`,
    downloading: `Downloading version ${u.available && u.available.version} · ${u.progress}%`,
    ready: `Version ${u.available && u.available.version} is ready to install`,
    error: `Could not check for updates: ${u.error}`
  }[u.status] || '';
  // The Store updates packaged copies, so there is nothing to check here.
  const store = !!state.runtime?.packaged;
  $('#updCheck').hidden = store;
  $('[data-key="autoUpdate"]')?.closest('.set').toggleAttribute('hidden', store);
  $('#updTxt').textContent = store ? 'Microsoft Store keeps this version up to date' : txt;
  $('#updBar').classList.toggle('show', u.status === 'downloading');
  $('#updBar i').style.width = (u.progress || 0) + '%';
  $('#updInstall').hidden = u.status !== 'ready';
  $('#updCheck').disabled = u.status === 'checking' || u.status === 'downloading';
}
Promise.all([hd.update(), hd.getState()]).then(([u, s]) => { state.runtime ??= s?.runtime; renderUpdate(u); });
hd.onUpdate(renderUpdate);
$('#updCheck').onclick = () => hd.updateCheck().then(renderUpdate);
$('#updInstall').onclick = () => hd.updateInstall();

const AGENTS = [
  { id: 'ai-claude', name: 'Claude Code', cmd: 'claude', icon: 'claude', color: '#d97757', by: 'Anthropic' },
  { id: 'ai-codex', name: 'Codex CLI', cmd: 'codex', icon: 'brain', color: '#10a37f', by: 'OpenAI' },
  { id: 'ai-gemini', name: 'Gemini CLI', cmd: 'gemini', icon: 'sparkle', color: '#4f8cff', by: 'Google' },
  { id: 'ai-aider', name: 'Aider', cmd: 'aider', icon: 'code', color: '#f59e0b', by: 'Open source' },
  { id: 'ai-copilot', name: 'Copilot CLI', cmd: 'copilot', icon: 'git', color: '#a371f7', by: 'GitHub' },
  { id: 'ai-ollama', name: 'Ollama', cmd: 'ollama run llama3.2', icon: 'terminal', color: '#e5e7eb', by: 'Local models' }
];
const agentAdded = (a) => state.commands.some((c) => c.id === a.id || (a.id === 'ai-claude' && c.id === 'claude'));
function renderAgents() {
  const grid = $('#agentGrid');
  grid.innerHTML = '';
  for (const a of AGENTS) {
    const on = agentAdded(a);
    const b = document.createElement('div');
    b.className = 'agent' + (on ? ' on' : '');
    b.style.setProperty('--c', a.color);
    b.innerHTML = `<span class="ag-ic">${Icon(a.icon)}</span><div class="ag-t"><b></b><small></small></div><button class="btn sm ${on ? 'ghost' : 'primary'}">${on ? Icon('check') + 'Added' : Icon('plus') + 'Add'}</button>`;
    b.querySelector('b').textContent = a.name;
    b.querySelector('small').textContent = `${a.by} · ${a.cmd}`;
    b.querySelector('button').onclick = () => {
      if (agentAdded(a)) saveCmds(state.commands.filter((c) => c.id !== a.id && !(a.id === 'ai-claude' && (c.id === 'claude' || c.id === 'claude-c'))));
      else { saveCmds([{ id: a.id, name: a.name, icon: a.icon, color: a.color, cmd: a.cmd, mode: 'terminal' }, ...state.commands]);  }
    };
    grid.appendChild(b);
  }
  const custom = document.createElement('button');
  custom.className = 'agent custom';
  custom.innerHTML = `<span class="ag-ic">${Icon('plus')}</span><div class="ag-t"><b>Custom AI</b><small>Any command: a script, an API client, another CLI…</small></div>`;
  custom.onclick = () => openEditor({ name: '', icon: 'brain', color: '#9d7bff', cmd: '', mode: 'terminal' }, true);
  grid.appendChild(custom);
}

const NOTIFY_TABS = [
  { id: 'claude', name: 'Claude Code' },
  { id: 'codex', name: 'Codex CLI' },
  { id: 'aider', name: 'Aider' },
  { id: 'any', name: 'Any tool' }
];
let notifyTab = 'any';
const escHtml = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
function snippet(label, text) {
  return `<div class="snip"><div class="snip-h">${label}<button class="snip-copy">Copy</button></div><pre>${escHtml(text)}</pre></div>`;
}
async function renderNotify() {
  $('#notifyTabs').innerHTML = NOTIFY_TABS.map((t) => `<button data-t="${t.id}" class="${t.id === notifyTab ? 'on' : ''}">${t.name}</button>`).join('');
  const body = $('#notifyBody');
  if (notifyTab === 'claude') {
    body.innerHTML = `<p>HoverDock can add its hooks to Claude Code for you. Your existing hooks are kept and a backup is made.</p>
      <div class="hook-status" id="hookStatus"><i></i><span>Checking…</span></div>
      <div class="row"><button class="btn primary" id="hookInstall">Enable</button><button class="btn ghost" id="hookRemove">Disable</button></div>
      <div class="hook-extra">
        <label class="chk"><input type="checkbox" class="sw" id="hookApproval"> <span>Answer permission requests in the island<small>Read the command, then allow or deny it. Without an answer in one minute, Claude Code asks in the terminal.</small></span></label>
        <label class="chk"><input type="checkbox" class="sw" id="hookLimits"> <span>Show my Claude limits<small>Runs in front of your status line and keeps it as it is. Needs a Pro or Max plan.</small></span></label>
      </div>
      <small class="muted" id="hookPath"></small>`;
    $('#hookApproval').onchange = async (e) => loadHooks(await hd.claudeApproval(e.target.checked));
    $('#hookLimits').onchange = async (e) => loadHooks(await hd.claudeLimits(e.target.checked));
    $('#hookInstall').onclick = async () => { await loadHooks(await hd.claudeInstallHooks()); loadHooks();  };
    $('#hookRemove').onclick = async () => { await loadHooks(await hd.claudeRemoveHooks()); loadHooks(); };
    loadHooks();
  } else if (notifyTab === 'codex') {
    const c = await hd.agentNotifyCommand('Codex');
    body.innerHTML = `<p>Codex runs a program when a turn finishes. Add this line to <code>~/.codex/config.toml</code>:</p>` +
      snippet('config.toml', 'notify = ' + JSON.stringify(c.parts));
  } else if (notifyTab === 'aider') {
    const c = await hd.agentNotifyCommand('Aider');
    body.innerHTML = `<p>Start Aider with a notification command:</p>` + snippet('Terminal', `aider --notifications --notifications-command "${c.line.replace(/"/g, '\\"')}"`);
  } else {
    const done = await hd.agentNotifyCommand('My AI');
    const att = await hd.agentNotifyCommand('My AI', 'agent-attention');
    body.innerHTML = `<p>Any tool that can run a command when it finishes (a hook, a script, a Makefile) can notify HoverDock. Change the name to whatever you like; add <code>--hd-message "text"</code> to show your own message.</p>` +
      snippet('When it finishes', done.line) + snippet('When it needs you', att.line);
  }
  body.insertAdjacentHTML('beforeend', `<div class="row notify-test"><button class="btn ghost sm" id="notifyTest">${Icon('bell')}Send a test notification</button></div>`);
  $('#notifyTest').onclick = () => hd.agentTest(NOTIFY_TABS.find((t) => t.id === notifyTab).name.replace('Any tool', 'My AI'));
  body.querySelectorAll('.snip-copy').forEach((b) => (b.onclick = () => {
    navigator.clipboard.writeText(b.closest('.snip').querySelector('pre').textContent);
    b.textContent = 'Copied';
    setTimeout(() => (b.textContent = 'Copy'), 1400);
  }));
}
$('#notifyTabs').addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) { notifyTab = b.dataset.t; renderNotify(); } });

async function loadHooks(r) {
  if (!$('#hookStatus')) return;
  r = r || (await hd.claudeHooks());
  const st = $('#hookStatus');
  if (!st) return;
  st.classList.toggle('on', !!r.installed);
  st.querySelector('span').textContent = r.error ? r.error : r.installed ? 'Enabled. The notch tells you when Claude Code is done or needs you' : 'Not enabled';
  $('#hookInstall').disabled = !!r.installed;
  $('#hookRemove').disabled = !r.installed;
  $('#hookApproval').checked = !!r.approval;
  $('#hookLimits').checked = !!r.limits;
  if (r.path) $('#hookPath').textContent = 'Writes hooks to ' + r.path + ' (a backup is kept next to it).';
}

function setUsageVisible(u) {
  const has = !!(u && u.available && u.week && u.week.some((d) => d.total > 0));
  $('#claudeCard').hidden = !has;
  $('#noUsageCard').hidden = has;
}
hd.onClaude(setUsageVisible);
hd.claudeUsage().then(setUsageVisible);

const ICONS = { run: Icon('play'), up: Icon('up'), del: Icon('trash'), edit: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h4L19 9l-4-4L4 16z"/><path d="m13.5 6.5 4 4"/></svg>' };
function renderCmds() {
  const list = $('#cmdList');
  list.innerHTML = '';
  state.commands.forEach((c, i) => {
    const row = document.createElement('div');
    row.className = 'cmd-row';
    row.style.setProperty('--i', i);
    row.style.setProperty('--c', c.color || '#9d7bff');
    row.innerHTML = `
      <div class="ic">${Icon(c.icon)}</div>
      <div class="meta"><div class="nm"><span class="n"></span>${i < 6 ? '<span class="pin">pinned</span>' : ''}</div><code></code></div>
      <span class="tag">${c.mode === 'silent' ? 'background' : 'terminal'}</span>
      <button class="icon-btn run" title="Run">${ICONS.run}</button>
      <button class="icon-btn up" title="Move up" ${i === 0 ? 'disabled' : ''}>${ICONS.up}</button>
      <button class="icon-btn edit" title="Edit">${ICONS.edit}</button>
      <button class="icon-btn del" title="Delete">${ICONS.del}</button>`;
    row.querySelector('.n').textContent = c.name;
    row.querySelector('code').textContent = c.cmd;
    row.querySelector('.run').onclick = () => { hd.run(c.id);  };
    row.querySelector('.edit').onclick = () => openEditor(c);
    row.querySelector('.up').onclick = () => {
      const l = [...state.commands];
      [l[i - 1], l[i]] = [l[i], l[i - 1]];
      saveCmds(l);
    };
    row.querySelector('.del').onclick = () => {
      row.style.transition = 'all .3s';
      row.style.opacity = '0';
      row.style.transform = 'translateX(30px)';
      setTimeout(() => saveCmds(state.commands.filter((x) => x.id !== c.id)), 250);
    };
    list.appendChild(row);
  });
}
async function saveCmds(list) { applyState(await hd.saveCommands(list)); }
$('#resetCmds').onclick = async () => applyState(await hd.resetCommands());

const modal = $('#modal');
const form = $('#cmdForm');
const F = form.elements;
const iconPick = $('#iconPick');
iconPick.innerHTML = Icon.PICKABLE.map((n) => `<button type="button" data-n="${n}" title="${n}">${Icon(n)}</button>`).join('');
function pickIcon(n) {
  F.icon.value = n;
  iconPick.querySelectorAll('button').forEach((b) => b.classList.toggle('on', b.dataset.n === n));
}
iconPick.addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) pickIcon(b.dataset.n); });
F.color.addEventListener('input', () => iconPick.style.setProperty('--c', F.color.value));
let editing = null;
function openEditor(c, isNew = false) {
  editing = isNew ? null : c || null;
  $('#modalTitle').textContent = isNew && c && c.icon === 'brain' ? 'Custom AI' : editing ? 'Edit command' : 'New command';
  pickIcon(c && Icon.has(c.icon) ? c.icon : 'terminal');
  F.name.value = c?.name || '';
  F.cmd.value = c?.cmd || '';
  F.color.value = c?.color || '#9d7bff';
  iconPick.style.setProperty('--c', F.color.value);
  form.querySelector(`input[name=mode][value=${c?.mode || 'terminal'}]`).checked = true;
  modal.classList.add('show');
  setTimeout(() => F.name.focus(), 80);
}
$('#addCmd').onclick = () => openEditor(null);
$('#cancelCmd').onclick = () => modal.classList.remove('show');
modal.addEventListener('mousedown', (e) => e.target === modal && modal.classList.remove('show'));
form.onsubmit = (e) => {
  e.preventDefault();
  const item = {
    id: editing?.id || 'c' + Date.now().toString(36),
    name: F.name.value.trim(),
    icon: F.icon.value || 'terminal',
    color: F.color.value,
    cmd: F.cmd.value.trim(),
    mode: form.querySelector('input[name=mode]:checked').value
  };
  const list = editing ? state.commands.map((x) => (x.id === editing.id ? item : x)) : [...state.commands, item];
  modal.classList.remove('show');
  saveCmds(list);
};

const settingsTimers=new Map();
$$('[data-key]').forEach((el) => {
  const evt = el.type === 'checkbox' ? 'change' : 'input';
  el.addEventListener(evt, () => {
    const key = el.dataset.key;
    const val = el.type === 'checkbox' ? el.checked : el.type === 'range' ? Number(el.value) : el.value;
    clearTimeout(settingsTimers.get(key));
    settingsTimers.set(key,setTimeout(() => hd.saveSettings({ [key]: val }), el.type === 'text' ? 400 : 0));
  });
});
$$('[data-seg]').forEach((seg) => seg.addEventListener('click', (e) => {
  const b = e.target.closest('button');
  if (b) hd.saveSettings({ [seg.dataset.seg]: b.dataset.v });
}));
$('#resetPos').onclick = () => hd.saveSettings({ notchOffset: 0 });
$('#openData').onclick = () => hd.openDataFolder();
function fillSettings() {
  $$('[data-key]').forEach((el) => {
    if (document.activeElement === el) return;
    const v = state.settings[el.dataset.key];
    if (el.type === 'checkbox') el.checked = !!v;
    else el.value = v ?? '';
    if (el.type === 'range') paintRange(el);
  });
  $$('[data-seg]').forEach((seg) => seg.querySelectorAll('button').forEach((b) => b.classList.toggle('on', b.dataset.v === state.settings[seg.dataset.seg])));
  const w = state.settings.weather || {};
  window.Extras?.settings(state.settings);
  $('#wxOn').checked = !!w.enabled;
  $('#wxCur').toggleAttribute('data-raw', !!w.name);
  $('#wxCur').textContent = w.name ? w.name : 'Not set yet';
  $$('#wxUnit button').forEach((b) => b.classList.toggle('on', b.dataset.v === (w.unit || 'c')));
}

let wxTimer;
$('#wxOn').onchange = (e) => hd.saveSettings({ weather: { ...state.settings.weather, enabled: e.target.checked } });
$$('#wxUnit button').forEach((b) => (b.onclick = () => hd.saveSettings({ weather: { ...state.settings.weather, unit: b.dataset.v } })));
$('#wxQuery').addEventListener('input', (e) => {
  clearTimeout(wxTimer);
  const q = e.target.value;
  wxTimer = setTimeout(async () => {
    const res = await hd.weatherSearch(q);
    const box = $('#wxResults');
    box.innerHTML = '';
    res.forEach((r) => {
      const b = document.createElement('button');
      b.innerHTML = `<b></b><span></span>`;
      b.querySelector('b').textContent = r.name;
      b.querySelector('span').textContent = r.detail;
      b.onclick = () => {
        hd.saveSettings({ weather: { ...state.settings.weather, enabled: true, name: r.name, lat: r.lat, lon: r.lon } });
        box.innerHTML = '';
        $('#wxQuery').value = '';
      };
      box.appendChild(b);
    });
    box.classList.toggle('show', res.length > 0);
  }, 300);
});

function renderFoot() {
  $('#muteBtn').innerHTML = Icon(state.settings.sounds ? 'volume' : 'mute');
  $('#muteBtn').classList.toggle('muted', !state.settings.sounds);
  $('#awakeBtn').innerHTML = Icon('coffee');
  $('#awakeBtn').classList.toggle('awake', !!state.settings.keepAwake);
  $('#awakeBtn').title = state.settings.keepAwake ? 'Keep awake is on' : 'Keep awake';
}
$('#muteBtn').onclick = () => hd.saveSettings({ sounds: !state.settings.sounds });
$('#awakeBtn').onclick = () => hd.saveSettings({ keepAwake: !state.settings.keepAwake });
$('#volTest').innerHTML = Icon('play');
let actx;
$('#volTest').onclick = () => {
  try {
    actx = actx || new AudioContext();
    const o = actx.createOscillator(), g = actx.createGain(), t = actx.currentTime;
    o.frequency.setValueAtTime(520, t);
    o.frequency.exponentialRampToValueAtTime(880, t + 0.12);
    g.gain.setValueAtTime(0.0001, t);
    g.gain.exponentialRampToValueAtTime(Math.max(0.0002, 0.12 * (state.settings.volume ?? 0.6)), t + 0.02);
    g.gain.exponentialRampToValueAtTime(0.0001, t + 0.2);
    o.connect(g).connect(actx.destination);
    o.start(t); o.stop(t + 0.22);
  } catch {}
};

const presetsEl = $('#presets');
presetsEl.innerHTML = Theme.PRESETS.map((p) => `
  <button class="preset" data-id="${p.id}" style="--pa:${p.accent};--pb:${p.base};--p1:${p.g1};--p2:${p.g2};--p3:${p.g3}">
    <div class="pv ${p.glass ? 'glassy' : ''}"><i class="pv1"></i><i class="pv2"></i><span class="pv-notch"></span><span class="pv-dot"></span><span class="pv-check">${Icon('check')}</span></div>
    <b>${p.name}</b>
  </button>`).join('') + `
  <button class="preset custom" data-id="custom">
    <div class="pv"><span class="pv-plus">${Icon('palette')}</span><span class="pv-check">${Icon('check')}</span></div>
    <b>Custom</b>
  </button>`;
presetsEl.addEventListener('click', (e) => {
  const b = e.target.closest('.preset');
  if (!b) return;
  const p = Theme.PRESETS.find((x) => x.id === b.dataset.id);
  if (p) saveTheme({ glass: false, soft: false, backdrop: 'none', image: false, ...p });
  else saveTheme({ id: 'custom', name: 'Custom' });
});
let themeTimer;
function saveTheme(patch, delay = 0) {
  const t = { ...state.settings.theme, ...patch };
  state.settings.theme = t;
  Theme.apply(t);
  renderTheme();
  clearTimeout(themeTimer);
  themeTimer = setTimeout(async () => applyState(await hd.setTheme(t)), delay);
}
$$('[data-t]').forEach((el) => {
  el.addEventListener(el.type === 'checkbox' ? 'change' : 'input', () => {
    const k = el.dataset.t;
    const v = el.type === 'checkbox' ? el.checked : el.type === 'range' ? Number(el.value) : el.value;
    const patch = { [k]: v };
    if (el.type === 'color') Object.assign(patch, { id: 'custom', name: 'Custom' });
    saveTheme(patch, 250);
  });
});
$('#imgPick').onclick = async () => {
  const r = await hd.pickThemeImage();
  if (r && r.error) alert(r.error);
  else if (r) applyState(r);
};
$('#imgRemove').onclick = async () => applyState(await hd.removeThemeImage());
$('#themeImport').onclick = async () => {
  const r = await hd.importTheme();
  if (r && r.error) alert(r.error);
  else if (r) { applyState(r);  }
};
$('#themeExport').onclick = async () => {
  const r = await hd.exportTheme();
};
let prevImgVer = -1;
async function renderTheme() {
  const t = state.settings.theme || Theme.DEFAULT;
  presetsEl.querySelectorAll('.preset').forEach((b) => b.classList.toggle('on', b.dataset.id === (Theme.PRESETS.some((p) => p.id === t.id) ? t.id : 'custom')));
  $$('[data-t]').forEach((el) => {
    if (document.activeElement === el) return;
    const v = t[el.dataset.t];
    if (el.type === 'checkbox') el.checked = el.dataset.t === 'animate' ? v !== false : !!v;
    else if (v != null) el.value = v;
  });
  $$('.img-opt').forEach((x) => x.classList.toggle('off', !t.image));
  $('#imgRemove').disabled = !t.image;
  if (t.imageVer !== prevImgVer) {
    prevImgVer = t.imageVer;
    const url = t.image ? await hd.themeImage() : null;
    $('#imgPrev').style.backgroundImage = url ? `url("${url}")` : '';
    $('#imgPrev').classList.toggle('has', !!url);
  }
}

const ISL_SWATCHES = ['#050507', '#0b0b14', '#101826', '#0f1a14', '#1a0f1f', '#1f1210', '#16161a', '#24203a'];
$('#islSwatches').innerHTML = ISL_SWATCHES.map((c) => `<button class="sw-c" data-c="${c}" style="background:${c}" title="${c}"></button>`).join('');
let islTimer;
function saveIsland(patch, delay = 0) {
  state.settings.island = { ...state.settings.island, ...patch };
  renderIsland();
  clearTimeout(islTimer);
  islTimer = setTimeout(() => hd.saveSettings({ island: patch }), delay);
}
$('#islSwatches').addEventListener('click', (e) => { const b = e.target.closest('.sw-c'); if (b) saveIsland({ bg: b.dataset.c }); });
$$('[data-isl]').forEach((el) => el.addEventListener('input', () => saveIsland({ [el.dataset.isl]: el.type === 'range' ? Number(el.value) : el.value }, 200)));
$$('[data-isl-seg]').forEach((seg) => seg.addEventListener('click', async (e) => {
  const b = e.target.closest('button');
  if (!b) return;
  if (seg.dataset.islSeg === 'style' && b.dataset.v === 'image' && !state.settings.island?.image) {
    const r = await hd.pickIslandImage();
    if (r && r.error) alert(r.error); else if (r) applyState(r);
    return;
  }
  saveIsland({ [seg.dataset.islSeg]: b.dataset.v });
}));
$('#islImgPick').onclick = async () => { const r = await hd.pickIslandImage(); if (r && r.error) alert(r.error); else if (r) applyState(r); };
$('#islImgRemove').onclick = async () => applyState(await hd.removeIslandImage());
let islImgVer = -1;
async function renderIsland() {
  const i = state.settings.island || {};
  const mock = $('#islMock');
  mock.style.setProperty('--m-bg', i.bg || '#050507');
  mock.style.setProperty('--m-op', i.opacity ?? 1);
  mock.style.setProperty('--m-glow', i.glow === 'accent' ? 'var(--accent)' : i.glow === 'custom' ? i.glowColor : '#1ed760');
  mock.style.setProperty('--m-glow-a', i.glow === 'off' ? 0 : i.glowStrength ?? 0.24);
  mock.style.setProperty('--m-dim', i.imageDim ?? 0.45);
  mock.style.setProperty('--m-blur', (i.imageBlur || 0) + 'px');
  mock.classList.toggle('st-lights', i.style === 'lights');
  mock.classList.toggle('st-image', i.style === 'image' && !!i.image);
  $$('[data-isl]').forEach((el) => { if (document.activeElement !== el && i[el.dataset.isl] != null) el.value = i[el.dataset.isl]; });
  $$('[data-isl-seg]').forEach((seg) => seg.querySelectorAll('button').forEach((b) => b.classList.toggle('on', b.dataset.v === i[seg.dataset.islSeg])));
  $$('#islSwatches .sw-c').forEach((b) => b.classList.toggle('on', b.dataset.c.toLowerCase() === (i.bg || '').toLowerCase()));
  $('#glowPick').classList.toggle('hide', i.glow !== 'custom');
  $$('.isl-img-opt').forEach((x) => x.classList.toggle('off', !(i.style === 'image' && i.image)));
  $('#islImgRemove').disabled = !i.image;
  if (i.imageVer !== islImgVer) {
    islImgVer = i.imageVer;
    const url = i.image ? await hd.islandImage() : null;
    mock.querySelector('.img').style.backgroundImage = url ? `url("${url}")` : '';
    $('#islImgPrev').style.backgroundImage = url ? `url("${url}")` : '';
    $('#islImgPrev').classList.toggle('has', !!url);
  }
}


const quitModal = $('#quitModal');
$('#quitBtn').onclick = () => { quitModal.classList.add('show');  };
$('#quitNo').onclick = () => quitModal.classList.remove('show');
$('#quitYes').onclick = () => hd.quit();
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') { modal.classList.remove('show'); quitModal.classList.remove('show'); }
});

function applyState(s) {
  state = s;
  renderCmds();
  renderAgents();
  fillSettings();
  fillFocusCfg();
  renderFoot();
  Theme.apply(s.settings.theme);
  renderIsland();
  renderTheme();
}
hd.onState(applyState);
hd.getState().then(applyState);

function renderPerf(st) {
  const s = st.settings || {}, rt = st.runtime || {};
  const perf = s.performance || 'auto';
  $$('#perfSeg button').forEach((b) => b.classList.toggle('on', b.dataset.v === perf));
  $('#perfTxt').textContent = perf === 'light' ? 'No blur or decorative motion. Easiest on the processor and graphics card'
    : perf === 'smooth' ? 'Every effect on, even on a modest computer'
    : rt.lite ? `Auto: Light on this computer${rt.lowEnd ? ' (4 cores or less, or under 8 GB of memory)' : rt.softwareRendering ? ' (drawing without the graphics card)' : ''}` : 'Auto: Smooth on this computer';
  $('#gpuOn').checked = !rt.softwareRendering;
  $('#gpuTxt').textContent = rt.gpuSafe && rt.softwareRendering ? 'Turned off after the graphics driver crashed. Switch it on to try again.' : 'Turn off if your PC freezes or flickers with HoverDock. Takes effect after a restart.';
}
$$('#perfSeg button').forEach((b) => (b.onclick = () => hd.saveSettings({ performance: b.dataset.v })));
$('#gpuOn').onchange = async (e) => {
  await hd.saveSettings({ hardwareAccel: e.target.checked });
  if (e.target.checked) await hd.gpuReset();
  $('#gpuRestartRow').hidden = false;
};
$('#gpuRestart').onclick = () => hd.relaunch();
hd.getState().then(renderPerf);
hd.onState(renderPerf);
$('#whatsNewBtn').onclick = () => hd.whatsNewOpen();
$('#aboutNew').onclick = () => hd.whatsNewOpen();

$('#aboutOs').textContent = { darwin: 'macOS', linux: 'Linux' }[hd.platform] || 'Windows';

const fmtBytes = (n) => (n >= 1e9 ? (n / 1e9).toFixed(1) + ' GB' : n >= 1e6 ? Math.round(n / 1e6) + ' MB' : n >= 1e3 ? Math.round(n / 1e3) + ' KB' : (n || 0) + ' B');
let opBusy = false;
function opMem(m) {
  if (!m) return;
  const pct = Math.round((m.used / m.total) * 100);
  $('#opMemPct').textContent = pct + '%';
  $('#opMemTxt').textContent = `${fmtBytes(m.used)} of ${fmtBytes(m.total)}`;
  const c = 2 * Math.PI * 50;
  $('#opRingFg').style.strokeDasharray = `${(c * pct) / 100} ${c}`;
  $('#opRing').classList.toggle('high', pct > 80);
}
function opJunk(scan) {
  const box = $('#opJunk');
  box.innerHTML = '';
  let total = 0;
  for (const p of scan.places) {
    total += p.size;
    const row = document.createElement('label');
    row.className = 'op-row' + (p.size ? '' : ' empty');
    row.innerHTML = `<input type="checkbox" ${p.safe && p.size ? 'checked' : ''} ${p.size ? '' : 'disabled'} data-id="${p.id}"><div><b></b><span></span></div><em>${p.size ? fmtBytes(p.size) : 'Clean'}</em>`;
    row.querySelector('b').textContent = p.name;
    row.querySelector('span').textContent = p.desc;
    box.appendChild(row);
  }
  $('#opJunkTotal').textContent = total ? fmtBytes(total) + ' found' : 'Nothing to clean';
  const sync = () => { $('#opClean').disabled = !$$('#opJunk input:checked').length; };
  box.onchange = sync;
  sync();
  opMem(scan.mem);
}
async function opScan() {
  $('#opJunkTotal').textContent = 'Scanning…';
  opJunk(await hd.optScan());
}
async function opStartup(list) {
  list = list || await hd.optStartup();
  const box = $('#opStartup');
  box.innerHTML = list.length ? '' : '<p class="muted">No startup apps found.</p>';
  for (const s of list) {
    const row = document.createElement('div');
    row.className = 'op-st' + (s.enabled ? '' : ' off');
    row.innerHTML = `<span class="op-st-ic">${s.icon ? `<img src="${s.icon}" alt="">` : Icon('app')}</span><div><b></b><span></span></div><em></em>`;
    row.querySelector('div > b').textContent = s.name;
    row.querySelector(':scope > div > span').textContent = s.cmd;
    row.querySelector('em').textContent = s.source;
    if (s.canToggle) {
      const sw = document.createElement('input');
      sw.type = 'checkbox'; sw.className = 'sw'; sw.checked = s.enabled;
      sw.onchange = async () => { sw.disabled = true; const r = await hd.optSetStartup(s.id, sw.checked); opStartup(r.list); };
      row.appendChild(sw);
    } else {
      const t = document.createElement('small');
      t.textContent = s.enabled ? 'On' : 'Off';
      t.title = 'Set for all users. Change it in Task Manager (needs administrator).';
      row.appendChild(t);
    }
    box.appendChild(row);
  }
}
const PAGE_OPEN = {
  optimize() {
    opScan();
    opStartup();
  },
  taskbar() { hd.taskbarGet().then(tbRender); }
};
function opSay(title, sub) { $('#opTitle').textContent = title; $('#opSub').textContent = sub; }
$('#opRescan').onclick = () => { opScan(); opStartup(); };
$('#opQuick').onclick = async () => {
  if (opBusy) return;
  opBusy = true;
  $('#opQuick').disabled = true;
  opSay('Tuning up…', hd.platform === 'win32' ? 'Clearing junk, freeing memory and refreshing DNS.' : 'Clearing junk and refreshing DNS.');
  const r = await hd.optQuick();
  opSay('All done', `Freed ${fmtBytes(r.freedDisk)} of disk space${hd.platform === 'win32' ? ` and ${fmtBytes(r.freedMem)} of memory` : ''}.`);
  $('#opQuick').disabled = false;
  opBusy = false;
  opScan();
};
$('#opClean').onclick = async () => {
  const ids = $$('#opJunk input:checked').map((i) => i.dataset.id);
  if (ids.includes('bin') && !confirm('Empty the Recycle Bin? This cannot be undone.')) return;
  $('#opClean').disabled = true;
  $('#opClean').textContent = 'Cleaning…';
  const r = await hd.optClean(ids);
  $('#opClean').textContent = 'Clean selected';
  opSay('Cleaned', `${fmtBytes(r.freed)} freed.`);
  opJunk(r.scan);
};
$('#opTrim').onclick = async () => {
  $('#opTrim').disabled = true;
  const r = await hd.optMemory();
  $('#opTrim').disabled = false;
  opMem(r.mem);
  opSay('Memory freed', `${fmtBytes(r.freed)} given back to your apps.`);
};
$('#opDns').onclick = async () => { await hd.optDns(); opSay('DNS refreshed', 'Sites that would not load may work now.'); };
$('#opTidy').onclick = () => hd.tidyRun();

const styles = [
  { style: 'island', margin: 5, radius: 0 },
  { style: 'island', margin: 2, radius: 6 },
  { style: 'floating', margin: 4, radius: 12 }
];
$$('#tbPresets button').forEach((btn,i) => btn.onclick = async () => tbRender(await hd.taskbarSet(styles[i])));
$('#tbMargin').oninput = e => $('#tbPreview').style.setProperty('--m', e.target.value + 'px');
function tbRender(t) {
  if (t) $$('#tbPresets button').forEach((btn,i) => btn.classList.toggle('on', Object.keys(styles[i]).every(k => t[k] === styles[i][k])));
  if (!t) return;
  $('#tbOn').checked = !!t.on;
  $('#tbOn').disabled = t.supported === false;
  $('#tbState').textContent = t.supported === false ? 'Only on Windows' : t.on ? 'On. Your taskbar floats in pills' : 'Off';
  $$('#tbStyle button').forEach((b) => b.classList.toggle('on', b.dataset.v === t.style));
  $$('#tbRadius button').forEach((b) => b.classList.toggle('on', +b.dataset.v === +t.radius));
  $('#tbMargin').value = t.margin;
  const pv = $('#tbPreview');
  pv.dataset.style = t.style;
  pv.classList.toggle('on', !!t.on);
  pv.style.setProperty('--m', t.margin + 'px');
  pv.style.setProperty('--r', t.radius ? t.radius + 'px' : '999px');
}
$('#tbOn').onchange = async (e) => tbRender(await hd.taskbarSet({ on: e.target.checked }));
$$('#tbStyle button').forEach((b) => (b.onclick = async () => tbRender(await hd.taskbarSet({ style: b.dataset.v }))));
$$('#tbRadius button').forEach((b) => (b.onclick = async () => tbRender(await hd.taskbarSet({ radius: +b.dataset.v }))));
$('#tbMargin').onchange = async (e) => tbRender(await hd.taskbarSet({ margin: +e.target.value }));
hd.onTaskbar(tbRender);

let mini = false;
try { mini = localStorage.getItem('railMini') === '1'; } catch {}
function setMini(on) {
  mini = on;
  document.body.classList.toggle('rail-mini', on);
  $('#railToggle').innerHTML = Icon(on ? 'right' : 'left');
  $('#railToggle').title = on ? 'Expand the sidebar' : 'Collapse the sidebar';
  try { localStorage.setItem('railMini', on ? '1' : ''); } catch {}
  $('#railToggle').setAttribute('aria-expanded',String(!on));
  $('#railToggle').setAttribute('aria-label',$('#railToggle').title);
  if (on) search.value = '';
  showGroup(groupOf(page));
}
setMini(mini);
$('#railToggle').onclick = () => setMini(!mini);


function fmtRange(r) {
  const step = Number(r.step) || 1, v = Number(r.value);
  return step >= 1 ? String(Math.round(v)) : v.toFixed(step >= 0.1 ? 1 : 2);
}
function paintRange(r) {
  const min = Number(r.min) || 0, max = Number(r.max) || 100;
  r.style.setProperty('--p', ((Number(r.value) - min) / (max - min || 1)) * 100 + '%');
  const badge = r.closest('.set') && r.closest('.set').querySelector(':scope > .rv');
  if (badge) badge.textContent = fmtRange(r);
}
$$('.set input[type=range]').forEach((r) => {
  const set = r.closest('.set');
  if (!set.querySelector(':scope > .rv')) {
    set.classList.add('has-range');
    const badge = document.createElement('em');
    badge.className = 'rv';
    set.insertBefore(badge, set.children[1] || null);
  }
  paintRange(r);
});
document.addEventListener('input', (e) => { if (e.target.matches && e.target.matches('input[type=range]')) paintRange(e.target); });
setInterval(() => { if (document.visibilityState === 'visible') $$('.page.active input[type=range]').forEach(paintRange); }, 700);

const ISLAND_TABS = ALL_TABS.map(t=>[t.id,t.icon,t.title]);
function renderTabPick(st) {
  const box = $('#tabPick');
  if (!box) return;
  const on = normalizeTabs(st.settings?.islandTabs);
  const off = ISLAND_TABS.map((t) => t[0]).filter((id) => !on.includes(id));
  const item = (id, shown, i) => {
    const t = ISLAND_TABS.find((x) => x[0] === id);
    const lock = shown && on.length === 1;
    return `<div class="tp-item${shown ? ' on' : ''}" data-id="${id}">${Icon(t[1])}<b>${t[2]}</b>`
      + (shown && !lock ? `<button data-act="up" title="Move left"${i <= 0 ? ' disabled' : ''}>${Icon('left')}</button><button data-act="down" title="Move right"${i >= on.length - 1 ? ' disabled' : ''}>${Icon('right')}</button>` : '')
      + (lock ? '' : `<button data-act="${shown ? 'hide' : 'show'}" title="${shown ? 'Remove from the island' : 'Add to the island'}">${Icon(shown ? 'x' : 'plus')}</button>`)
      + '</div>';
  };
  box.innerHTML = on.map((id, i) => item(id, true, i)).join('') + off.map((id) => item(id, false)).join('');
  box.onclick = (e) => {
    const b = e.target.closest('button[data-act]');
    if (!b) return;
    const id = b.closest('.tp-item').dataset.id;
    const list = on.slice();
    const i = list.indexOf(id);
    if (b.dataset.act === 'hide') list.splice(i, 1);
    else if (b.dataset.act === 'show') list.push(id);
    else if (b.dataset.act === 'up' && i > 0) [list[i - 1], list[i]] = [list[i], list[i - 1]];
    else if (b.dataset.act === 'down' && i < list.length - 1) [list[i + 1], list[i]] = [list[i], list[i + 1]];
    hd.saveSettings({ islandTabs: list });
  };
}
hd.onState(renderTabPick);
hd.getState().then(renderTabPick);

/* Settings: links to each section, the visible one is marked */
(() => {
  const nav = $('#setNav'), scroller = $('.shell main') || $('main');
  const heads = $$('.page[data-page="settings"] .sec-t');
  const links = heads.map((head) => {
    const b = document.createElement('button');
    b.textContent = head.firstChild.data.trim();
    b.onclick = () => scroller.scrollBy({ top: head.getBoundingClientRect().top - nav.getBoundingClientRect().bottom - 14, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
    nav.append(b);
    return b;
  });
  const mark = () => {
    if (!nav.offsetParent) return;
    const line = nav.getBoundingClientRect().bottom + 40;
    const shown = heads.map((h, i) => (h.offsetParent ? i : -1)).filter((i) => i >= 0);
    links.forEach((b, i) => (b.hidden = !shown.includes(i)));
    const end = scroller.scrollTop + scroller.clientHeight >= scroller.scrollHeight - 4;
    const at = end ? shown[shown.length - 1] : shown.filter((i) => heads[i].getBoundingClientRect().top <= line).pop() ?? shown[0];
    links.forEach((b, i) => {
      if (b.classList.toggle('on', i === at)) nav.scrollLeft = b.offsetLeft - nav.clientWidth / 2 + b.offsetWidth / 2;
    });
  };
  scroller.addEventListener('scroll', mark, { passive: true });
  new ResizeObserver(mark).observe(nav);
  mark();
})();

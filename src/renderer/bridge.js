(function () {
  const T = window.__TAURI__;
  const call = (ch, args) => T.core.invoke('hd', { ch, args: args.map((a) => (a === undefined ? null : a)) });
  const invoke = (ch) => (...args) => call(ch, args);
  const send = (ch) => (...args) => { call(ch, args).catch(() => {}); };
  const on = (ch) => (cb) => {
    let off = null, dead = false;
    T.event.listen(ch, (e) => cb(e.payload)).then((u) => { if (dead) u(); else off = u; });
    return () => { dead = true; if (off) off(); };
  };
  const bytes = (v) => {
    if (!(v instanceof Uint8Array)) return v;
    let s = '';
    for (let i = 0; i < v.length; i += 0x8000) s += String.fromCharCode.apply(null, v.subarray(i, i + 0x8000));
    return btoa(s);
  };

  const LITE_CSS = `
html.lite *, html.lite *::before, html.lite *::after { backdrop-filter: none !important; -webkit-backdrop-filter: none !important; }
html.lite #themeBg i, html.lite .island-bg i, html.lite .stage-glow, html.lite .isl-mock-bg i, html.lite .preset .pv1, html.lite .preset .pv2,
html.lite .cat-glow, html.lite .cat-floor rect:first-child, html.lite .about-logo::before, html.lite .logo-wrap::before { display: none !important; }
html.lite #themeBg .tb-img { animation: none !important; filter: none !important; }
html.lite .dot span, html.lite .s-glow { box-shadow: none !important; }
`;
  const applyLite = (st) => document.documentElement.classList.toggle('lite', !!(st && st.runtime && st.runtime.lite));
  window.addEventListener('DOMContentLoaded', () => {
    const style = document.createElement('style');
    style.textContent = LITE_CSS;
    document.head.appendChild(style);
    call('state:get', []).then(applyLite).catch(() => {});
  });
  T.event.listen('state', (e) => applyLite(e.payload));

  const win = T.webviewWindow.getCurrentWebviewWindow();

  const MAC = /Mac/.test(navigator.userAgent);
  if (MAC) {
    document.documentElement.classList.add('os-darwin');
    // WebKit has no -webkit-app-region, so the header areas start a window drag here.
    document.addEventListener('mousedown', (e) => {
      if (e.button !== 0 || !e.target.closest || win.label !== 'menu') return;
      const zone = e.target.closest('.shell-head, .rail-top, body[data-single="1"] .subnav');
      if (!zone || e.target.closest('button, input, label, select, a')) return;
      const nav = e.target.closest('.subnav');
      if (nav && nav !== zone) return;
      e.preventDefault();
      win.startDragging().catch(() => {});
    });
    const WORDS = [
      [/Whatever is playing in Spotify, or in any app that uses the Windows media controls\./, 'Whatever is playing in Spotify or Apple Music.'],
      [/It is encrypted and stored only on this PC\./, 'It is stored only on this Mac, in a file only your account can read.'],
      [/free up memory and choose what starts with your PC\. Nothing here needs administrator rights, and files that are in use are always skipped\./, 'and refresh DNS. Nothing here needs administrator rights. Temporary files from the last 7 days are kept.'],
      [/Clear out junk,/, 'Clear out junk'],
      [/Removes temporary files and crash reports, frees memory and refreshes DNS\./, 'Removes temporary files older than 7 days and refreshes DNS.'],
      [/Start with Windows/, 'Start at login'],
      [/Windows Task Manager/, 'Activity Monitor'],
      [/Caps Lock \/ Num Lock/, 'Caps Lock'], [/when you press them/, 'when you press it'],
      [/Command \(cmd\)/, 'Command (shell)'],
      [/Stop the PC/, 'Stop the Mac'], [/\b(this|your|the) PC\b/g, '$1 Mac'],
      [/Ctrl \+ Alt/g, 'Control + Option'], [/Ctrl\+K/, 'Command+K'], [/Ctrl K/, '⌘K']
    ];
    const KEYS = { Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Super: '⌘' };
    const translate = (t) => WORDS.reduce((s, [a, b]) => s.replace(a, b), t);
    // Runs once on the page's own markup, before any user content is loaded into it.
    window.addEventListener('DOMContentLoaded', () => {
      const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) {
        const n = walk.currentNode;
        if (n.parentElement.closest('script, style, textarea')) continue;
        if (n.parentElement.tagName === 'KBD' && KEYS[n.data]) { n.data = KEYS[n.data]; continue; }
        const next = translate(n.data);
        if (next !== n.data) n.data = next;
      }
      for (const el of document.querySelectorAll('[title], [placeholder]')) {
        for (const k of ['title', 'placeholder']) if (el.hasAttribute(k)) el.setAttribute(k, translate(el.getAttribute(k)).replace('Control + Option+K', '⌃⌥K').replace('Ctrl+Alt+K', '⌃⌥K'));
      }
    });
  }
  // macOS reports drag positions in points, other systems in pixels.
  const dragRatio = () => (/Mac/.test(navigator.userAgent) ? 1 : window.devicePixelRatio || 1);
  let dragTarget = null;
  const fire = (type, x, y, paths) => {
    const ratio = dragRatio();
    const el = document.elementFromPoint(x / ratio, y / ratio) || document.body;
    const files = (paths || []).map((p) => ({ path: p, name: p.split(/[\\/]/).pop() }));
    const dt = { types: ['Files'], files, dropEffect: 'copy', effectAllowed: 'all', getData: () => '', setData() {} };
    const ev = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(ev, 'dataTransfer', { value: dt });
    Object.defineProperty(ev, 'clientX', { value: x / ratio });
    Object.defineProperty(ev, 'clientY', { value: y / ratio });
    el.dispatchEvent(ev);
    return el;
  };
  win.onDragDropEvent((e) => {
    const p = e.payload, pos = p.position || { x: 0, y: 0 };
    if (p.type === 'enter') { dragTarget = fire('dragenter', pos.x, pos.y, p.paths); fire('dragover', pos.x, pos.y, p.paths); }
    else if (p.type === 'over') {
      const ratio = dragRatio();
      const el = document.elementFromPoint(pos.x / ratio, pos.y / ratio);
      if (el !== dragTarget) { if (dragTarget) dragTarget.dispatchEvent(Object.assign(new Event('dragleave', { bubbles: true }), {})); dragTarget = fire('dragenter', pos.x, pos.y, []); }
      fire('dragover', pos.x, pos.y, []);
    } else if (p.type === 'drop') { fire('drop', pos.x, pos.y, p.paths); dragTarget = null; }
    else if (p.type === 'leave') {
      if (dragTarget) { const ev = new Event('dragleave', { bubbles: true }); Object.defineProperty(ev, 'dataTransfer', { value: { types: ['Files'], files: [] } }); dragTarget.dispatchEvent(ev); }
      dragTarget = null;
    }
  });

  window.hd = {
    platform: /Windows/.test(navigator.userAgent) ? 'win32' : /Mac/.test(navigator.userAgent) ? 'darwin' : 'linux',
    whatsNew: invoke('whatsnew:get'),
    whatsNewOpen: send('whatsnew:open'),
    whatsNewClose: send('whatsnew:close'),
    whatsNewChangelog: send('whatsnew:changelog'),
    relaunch: invoke('app:relaunch'),
    gpuReset: invoke('gpu:reset'),
    trim: () => {},
    getState: invoke('state:get'),
    saveCommands: invoke('commands:save'),
    resetCommands: invoke('commands:reset'),
    saveSettings: invoke('settings:save'),
    onState: on('state'),
    run: send('command:run'),
    runRaw: send('command:raw'),
    setInteractive: send('island:interactive'),
    focusIsland: send('island:focus'),
    openIsland: send('island:open'),
    islandState: send('island:state'),
    pillRect: send('island:pill'),
    hz: send('hz'),
    onHz: on('hz'),
    openMenu: send('menu:open'),
    onMenuGo: on('menu:go'),
    minimize: send('win:minimize'),
    hide: send('win:hide'),
    quit: send('app:quit'),
    openDataFolder: send('open:folder'),
    openUrl: send('open:url'),
    openApp: send('open:app'),
    onToggle: on('island:toggle'),
    onCollapse: on('island:collapse'),
    onCursor: on('island:cursor'),
    onPointer: on('island:pointer'),
    onNx: on('island:nx'),
    islandOffset: send('island:offset'),
    onNotify: on('notify'),
    notifyAction: invoke('notify:action'),
    onHud: on('hud'),
    getMedia: invoke('media:get'),
    mediaCmd: send('media:cmd'),
    onMedia: on('media'),
    onMediaArt: on('media:art'),
    getVolume: invoke('volume:get'),
    setVolume: send('volume:set'),
    toggleMute: send('volume:mute'),
    onVolume: on('volume'),
    onStats: on('stats'),
    watchProcs: send('procs:watch'),
    killProc: (pids, name) => call('procs:kill', [{ pids, name }]),
    onProcs: on('procs'),
    ports: invoke('ports:list'),
    themeImage: invoke('theme:image'),
    desktopImage: invoke('theme:desktop'),
    onDesktopChanged: on('theme:desktop'),
    islandImage: invoke('island:image'),
    pickIslandImage: invoke('island:pickImage'),
    removeIslandImage: invoke('island:removeImage'),
    setTheme: invoke('theme:set'),
    pickThemeImage: invoke('theme:pickImage'),
    removeThemeImage: invoke('theme:removeImage'),
    importTheme: invoke('theme:import'),
    exportTheme: invoke('theme:export'),
    clips: invoke('clips:list'),
    clipCopy: invoke('clips:copy'),
    clipPin: invoke('clips:pin'),
    clipDelete: invoke('clips:delete'),
    clipClear: invoke('clips:clear'),
    clipPause: invoke('clips:pause'),
    onClips: on('clips'),
    shelf: invoke('shelf:list'),
    shelfAdd: invoke('shelf:add'),
    shelfRemove: invoke('shelf:remove'),
    shelfClear: invoke('shelf:clear'),
    shelfOpen: invoke('shelf:open'),
    shelfReveal: invoke('shelf:reveal'),
    shelfQr: invoke('shelf:qr'),
    shelfDrag: send('shelf:drag'),
    shelfPick: invoke('shelf:pick'),
    onShelf: on('shelf'),
    pathOf: (file) => (file && file.path) || '',
    tasks: invoke('tasks:get'),
    taskSave: invoke('tasks:save'),
    taskDelete: invoke('tasks:delete'),
    tasksClearDone: invoke('tasks:clearDone'),
    tasksReorder: invoke('tasks:reorder'),
    notesSave: invoke('notes:save'),
    onTasks: on('tasks'),
    focus: invoke('focus:get'),
    focusStart: invoke('focus:start'),
    focusPause: invoke('focus:pause'),
    focusResume: invoke('focus:resume'),
    focusStop: invoke('focus:stop'),
    focusSkip: invoke('focus:skip'),
    onFocus: on('focus'),
    apps: invoke('apps:list'),
    appLaunch: invoke('apps:launch'),
    appPin: invoke('apps:pin'),
    appBrowse: invoke('apps:browse'),
    appsInstalled: invoke('apps:installed'),
    appPinInstalled: invoke('apps:pinInstalled'),
    appOpenInstalled: invoke('apps:openInstalled'),
    links: invoke('links:list'),
    linkAdd: invoke('links:add'),
    linkRemove: invoke('links:remove'),
    linkOpen: invoke('links:open'),
    onLinks: on('links'),
    appRemove: invoke('apps:remove'),
    appsRestore: invoke('apps:restore'),
    onApps: on('apps'),
    weather: invoke('weather:get'),
    weatherRefresh: invoke('weather:refresh'),
    weatherSearch: invoke('weather:search'),
    onWeather: on('weather'),
    voice: invoke('voice:get'),
    voiceProcess: (wav, mode, history) => call('voice:process', [bytes(wav), mode, history]),
    voiceSpeak: (text) => call('voice:speak', [text]).then((b) => (b ? Uint8Array.from(atob(b), (c) => c.charCodeAt(0)) : null)),
    voiceSetKey: invoke('voice:setKey'),
    voiceTest: invoke('voice:test'),
    voiceSettings: invoke('voice:settings'),
    onVoice: on('voice'),
    onVoiceListen: on('voice:listen'),
    voiceListen: send('voice:listen'),
    walls: invoke('wall:list'),
    wallApply: invoke('wall:apply'),
    wallAdd: invoke('wall:add'),
    wallPick: invoke('wall:pick'),
    wallRemove: invoke('wall:remove'),
    wallStep: invoke('wall:step'),
    onWalls: on('wall'),
    rec: invoke('rec:get'),
    recReplay: invoke('rec:replay'),
    recRecord: invoke('rec:record'),
    recClip: invoke('rec:clip'),
    recClips: invoke('rec:clips'),
    recAction: invoke('rec:action'),
    recMics: invoke('rec:mics'),
    recSettings: invoke('rec:settings'),
    recOpenFolder: invoke('rec:openFolder'),
    recPickFolder: invoke('rec:pickFolder'),
    recDrag: send('rec:drag'),
    onRec: on('rec'),
    onRecClips: on('rec:list'),
    update: invoke('update:get'),
    updateCheck: invoke('update:check'),
    updateInstall: invoke('update:install'),
    onUpdate: on('update'),
    activity: invoke('activity:get'),
    onActivity: on('activity'),
    power: invoke('power:get'),
    powerRefresh: invoke('power:refresh'),
    powerApply: invoke('power:apply'),
    powerAuto: invoke('power:auto'),
    powerSensors: invoke('power:sensors'),
    powerAction: send('pc:power'),
    onPower: on('power'),
    tidyRun: invoke('tidy:run'),
    tidyUndo: invoke('tidy:undo'),
    onTidy: on('tidy'),
    onTidyPlan: on('tidy:plan'),
    tidyPick: invoke('tidy:pick'),
    tidyDone: send('tidy:done'),
    optScan: invoke('opt:scan'),
    optClean: invoke('opt:clean'),
    optMemory: invoke('opt:memory'),
    optDns: invoke('opt:dns'),
    optStartup: invoke('opt:startup'),
    optSetStartup: invoke('opt:setStartup'),
    optQuick: invoke('opt:quick'),
    taskbarGet: invoke('taskbar:get'),
    taskbarSet: invoke('taskbar:set'),
    onTaskbar: on('taskbar'),
    agentNotifyCommand: invoke('agents:notifyCommand'),
    agentTest: invoke('agents:test'),
    claudeUsage: invoke('claude:usage'),
    claudeHooks: invoke('claude:hooks'),
    claudeInstallHooks: invoke('claude:installHooks'),
    claudeRemoveHooks: invoke('claude:removeHooks'),
    claudeWatch: send('claude:watch'),
    onClaude: on('claude'),
    claudeApproval: invoke('claude:approval'),
    claudeLimits: invoke('claude:limits'),
    keys: invoke('keys:get'),
    keysSet: invoke('keys:set'),
    keysReset: invoke('keys:reset'),
    keysPause: invoke('keys:pause'),
    onKeys: on('keys'),
    approvals: invoke('approval:list'),
    approvalAnswer: invoke('approval:answer'),
    onApprovals: on('approvals'),
    quota: invoke('quota:get'),
    onQuota: on('quota'),
    toastsAccess: invoke('toasts:access'),
    toastsSet: invoke('toasts:set'),
    ocrStart: send('ocr:start'),
    ocrReady: send('ocr:ready'),
    ocrDone: send('ocr:done'),
    prompter: invoke('prompter:get'),
    prompterSave: invoke('prompter:save'),
    prompterOpen: send('prompter:open'),
    prompterClose: send('prompter:close'),
    onPrompter: on('prompter'),
    calendar: invoke('calendar:get'),
    calendarAdd: invoke('calendar:add'),
    calendarRemove: invoke('calendar:remove'),
    calendarRefresh: invoke('calendar:refresh'),
    calendarJoin: invoke('calendar:join'),
    onCalendar: on('calendar'),
    backupExport: invoke('backup:export'),
    backupImport: invoke('backup:import'),
    backupRestart: send('backup:restart')
  };
})();

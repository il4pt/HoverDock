// Cards added in 4.1: AI limits, live calendars, prompter, app notifications and backups.
(() => {
  const $ = (id) => document.getElementById(id);
  const names = { claude: 'Claude', codex: 'Codex' };
  const span = (ms) => {
    const m = Math.max(1, Math.round(ms / 60000));
    if (m < 60) return m + 'm';
    if (m < 1440) return Math.floor(m / 60) + 'h ' + (m % 60) + 'm';
    return Math.floor(m / 1440) + 'd ' + Math.floor((m % 1440) / 60) + 'h';
  };
  const left = (w) => Math.max(0, 100 - w.used);
  const reset = (w) => (w.reset > Date.now() ? 'Resets in ' + span(w.reset - Date.now()) : 'Not started');
  const tone = (w) => (left(w) <= 10 ? 'low' : left(w) <= 30 ? 'mid' : '');
  // The tighter window decides, because it is the one that stops the work.
  const tightest = (v) => [v.short, v.long].filter(Boolean).sort((a, b) => b.used - a.used)[0];

  window.Quota = {
    span,
    rings(q) {
      return Object.keys(names).filter((k) => q && q[k] && tightest(q[k])).map((k) => {
        const w = tightest(q[k]);
        return `<span class="q-ring ${tone(w)}" style="--p:${left(w)}" title="${names[k]}: ${left(w)}% left"><i>${Icon(k === 'claude' ? 'claude' : 'brain')}</i></span>`;
      }).join('');
    }
  };

  const el = (tag, text, cls) => { const n = document.createElement(tag); if (text != null) n.textContent = text; if (cls) n.className = cls; return n; };
  const raw = (n) => { n.setAttribute('data-raw', ''); return n; };
  const row = (...items) => { const r = el('div', null, 'p-row'); r.append(...items); return r; };
  const line = (t) => el('span', t, 'p-info');
  const card = (id, title, ...tools) => { const n = $(id); n.className = 'p-card'; n.replaceChildren(row(el('h2', title), ...tools)); return n; };
  function button(text, fn, cls = '') {
    const b = el('button', text, 'p-btn ' + cls);
    b.type = 'button';
    b.onclick = async () => { b.disabled = true; try { await fn(); } catch (e) { window.Plus.feedback(String(e)); } finally { b.disabled = false; } };
    return b;
  }

  if (!$('quotaCard')) return;

  /* AI limits */
  function drawQuota(q) {
    const n = card('quotaCard', 'AI limits');
    let any = false;
    for (const k of Object.keys(names)) {
      const v = q && q[k];
      if (!v) continue;
      any = true;
      for (const [key, label] of [['short', '5 hours'], ['long', 'Week']]) {
        const w = v[key];
        if (!w) continue;
        const bar = el('div', null, 'q-bar ' + tone(w));
        bar.append(el('i'));
        bar.firstChild.style.width = left(w) + '%';
        const name = el('div');
        name.append(el('b', names[k]), line(label));
        n.append(row(name, bar, el('b', left(w) + '% left', 'q-pct'), line(reset(w))));
      }
    }
    if (!any) n.append(line('Limits appear here after Codex runs on this computer, or after you turn on Claude limits below.'));
    else n.append(line('Read from local files on this computer. Updated when the tools are used.'));
  }
  hd.onQuota(drawQuota);
  hd.quota().then(drawQuota);

  /* Live calendars */
  let calendar = { links: [], events: [] };
  let adding = '';
  function drawCalendar(v) {
    if (v && Array.isArray(v.links)) calendar = v;
    const n = card('calendars', 'Live calendars', ...(calendar.links.length ? [button('Refresh', async () => drawCalendar(await hd.calendarRefresh()))] : []));
    const input = el('input');
    input.type = 'url'; input.value = adding; input.placeholder = 'Paste a secret iCal link';
    input.setAttribute('aria-label', 'iCal link');
    input.oninput = () => (adding = input.value);
    n.append(row(input, button('Add calendar', async () => {
      if (!input.value.trim()) return;
      const next = await hd.calendarAdd(input.value);
      adding = '';
      drawCalendar(next);
    })));
    if (!calendar.links.length) n.append(line('Google Calendar: Settings, your calendar, Secret address in iCal format. Outlook: Settings, Shared calendars, Publish, ICS. Anyone with the link can read the calendar, so HoverDock stores it with your API keys.'));
    for (const l of calendar.links) n.append(row(raw(el('b', l.host)), line(l.error || 'Connected'), button('Remove', async () => drawCalendar(await hd.calendarRemove(l.id)))));
    const list = el('div', null, 'p-scroll');
    for (const e of calendar.events.slice(0, 30)) {
      const when = new Date(e.at);
      const text = when.toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' }) + (e.allDay ? '' : ' · ' + when.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' }));
      const r = row(raw(el('b', e.name)), line(text));
      if (e.join) r.append(button('Join', () => hd.calendarJoin(e.join), 'primary'));
      list.append(r);
    }
    if (calendar.links.length) n.append(calendar.events.length ? list : line('Nothing in the next two weeks.'));
  }
  hd.onCalendar(drawCalendar);
  hd.calendar().then(drawCalendar);

  /* Prompter */
  async function drawPrompter() {
    let v = await hd.prompter();
    const n = card('prompterCard', 'Prompter', button('Open prompter', async () => { await save(); hd.prompterOpen(); }, 'primary'));
    const text = el('textarea');
    text.value = v.text || ''; text.rows = 6; text.maxLength = 60000; text.spellcheck = false;
    text.placeholder = 'Paste what you want to say';
    text.setAttribute('aria-label', 'Prompter text');
    let timer;
    const save = async (patch = {}) => { clearTimeout(timer); v = await hd.prompterSave({ text: text.value, ...patch }); };
    text.oninput = () => { clearTimeout(timer); timer = setTimeout(save, 500); };
    const range = (label, key, min, max) => {
      const i = el('input');
      i.type = 'range'; i.min = min; i.max = max; i.value = v[key];
      i.style.setProperty('--p', ((i.value - min) / (max - min)) * 100 + '%');
      i.setAttribute('aria-label', label);
      i.onchange = () => save({ [key]: Number(i.value) });
      return row(el('b', label), i);
    };
    const hide = el('input');
    hide.type = 'checkbox'; hide.className = 'sw'; hide.checked = v.hidden !== false;
    hide.onchange = () => save({ hidden: hide.checked });
    const label = el('label', null, 'p-row');
    const t = el('div');
    t.append(el('b', 'Hide from screen sharing'), line('Only you see the prompter in calls and recordings'));
    label.append(t, hide);
    n.append(text, range('Speed', 'speed', 10, 160), range('Text size', 'size', 16, 72), label, line('Space plays and pauses. Arrow keys change the speed. Esc closes.'));
  }
  drawPrompter();

  /* App notifications */
  const win = hd.platform === 'win32';
  if (win) {
    const sw = $('toastSwitch'), note = $('toastNote'), muted = $('toastMuted');
    window.Extras = {
      settings(s) {
        sw.checked = !!s.toastMirror;
        muted.replaceChildren(...(s.toastMuted || []).map((m) => {
          const b = raw(el('button', m.name + ' ×'));
          b.onclick = () => hd.saveSettings({ toastMuted: s.toastMuted.filter((x) => x.id !== m.id) });
          return b;
        }));
        muted.closest('.set').hidden = !(s.toastMuted || []).length;
      }
    };
    sw.onchange = async () => {
      const r = await hd.toastsSet(sw.checked);
      sw.checked = r.on;
      note.textContent = r.access === 'denied' ? 'Windows blocked this. Turn on notification access for HoverDock in the window that opened, then try again.'
        : r.access === 'unavailable' ? 'Windows does not offer notification access on this computer.'
        : note.dataset.text;
    };
    note.dataset.text = note.textContent;
    $('ocrButton').onclick = () => hd.ocrStart();
  } else {
    for (const id of ['toastSection', 'toastList', 'ocrRow']) $(id)?.remove();
  }

  /* Backup */
  $('backupExport').onclick = async () => {
    try { const f = await hd.backupExport(); if (f) window.Plus.feedback('Settings saved'); } catch (e) { window.Plus.feedback(String(e)); }
  };
  $('backupImport').onclick = async () => {
    try {
      if (!(await hd.backupImport())) return;
      hd.backupRestart();
    } catch (e) { window.Plus.feedback(String(e)); }
  };
})();

(function () {
  const hd = window.hd;
  const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
  const h = (html) => {
    const t = document.createElement('template');
    t.innerHTML = html.trim();
    return t.content.firstElementChild;
  };
  const pad = (n) => String(n).padStart(2, '0');
  const ymd = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  const today = () => ymd(new Date());
  const addDays = (d, n) => { const x = new Date(d); x.setDate(x.getDate() + n); return x; };
  const parseYmd = (s) => { const [y, m, d] = s.split('-').map(Number); return new Date(y, m - 1, d); };
  const fmtBytes = (b) => (b == null ? '' : b < 1024 ? b + ' B' : b < 1024 ** 2 ? (b / 1024).toFixed(0) + ' KB' : b < 1024 ** 3 ? (b / 1024 ** 2).toFixed(1) + ' MB' : (b / 1024 ** 3).toFixed(2) + ' GB');
  const fmtNum = (n) => (n >= 1e9 ? (n / 1e9).toFixed(2) + 'B' : n >= 1e6 ? (n / 1e6).toFixed(1) + 'M' : n >= 1e3 ? (n / 1e3).toFixed(1) + 'K' : String(n));
  const ago = (t) => {
    const s = Math.max(1, Math.round((Date.now() - t) / 1000));
    if (s < 60) return 'just now';
    if (s < 3600) return Math.floor(s / 60) + 'm ago';
    if (s < 86400) return Math.floor(s / 3600) + 'h ago';
    return Math.floor(s / 86400) + 'd ago';
  };
  const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
  const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  function dueLabel(due) {
    if (!due) return '';
    const t = today();
    if (due === t) return 'Today';
    if (due === ymd(addDays(new Date(), 1))) return 'Tomorrow';
    if (due === ymd(addDays(new Date(), -1))) return 'Yesterday';
    const d = parseYmd(due);
    const diff = Math.round((d - parseYmd(t)) / 86400000);
    if (diff > 0 && diff < 7) return d.toLocaleDateString('en-US', { weekday: 'long' });
    return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
  }
  const PRIO = [
    { label: 'No priority', color: 'rgba(255,255,255,.35)' },
    { label: 'Low', color: '#38bdf8' },
    { label: 'Medium', color: '#fbbf24' },
    { label: 'High', color: '#fb7185' }
  ];

  // Quick-add words work in English and in the interface language.
  const words = (list, own) => [...list, ...own.map((w) => t(w).replace(/^!/, '').toLowerCase())];
  const QUICK = {
    high: words(['high', 'h', '3'], ['!high']), medium: words(['medium', 'med', 'm', '2'], ['!medium']), low: words(['low', 'l', '1'], ['!low']),
    today: words(['today', 'tod'], ['today']), tomorrow: words(['tomorrow', 'tmr', 'tom'], ['tomorrow']), week: words(['next week'], ['next week'])
  };

  function parseQuick(text) {
    let title = ' ' + text + ' ';
    let priority = 0, due = null;
    const pm = title.match(new RegExp(`\\s!(${[...QUICK.high, ...QUICK.medium, ...QUICK.low].join('|')})\\s`, 'i'));
    if (pm) {
      const v = pm[1].toLowerCase();
      priority = QUICK.high.includes(v) ? 3 : QUICK.medium.includes(v) ? 2 : 1;
      title = title.replace(pm[0], ' ');
    }
    const wd = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];
    const dm = title.match(new RegExp(`\\s(${[...QUICK.today, ...QUICK.tomorrow, ...QUICK.week].join('|')}|(mon|tue|wed|thu|fri|sat|sun)[a-z]*|\\d{4}-\\d{2}-\\d{2})\\s`, 'i'));
    if (dm) {
      const v = dm[1].toLowerCase();
      if (QUICK.today.includes(v)) due = today();
      else if (QUICK.tomorrow.includes(v)) due = ymd(addDays(new Date(), 1));
      else if (QUICK.week.includes(v)) due = ymd(addDays(new Date(), 7));
      else if (/^\d{4}-\d{2}-\d{2}$/.test(v)) due = v;
      else {
        const target = wd.indexOf(v.slice(0, 3));
        const cur = new Date().getDay();
        due = ymd(addDays(new Date(), ((target - cur + 7) % 7) || 7));
      }
      title = title.replace(dm[0], ' ');
    }
    return { title: title.trim().replace(/\s+/g, ' '), priority, due };
  }

  function tasks(el, opts = {}) {
    const compact = !!opts.compact;
    el.classList.add('tk');
    if (compact) el.classList.add('compact');
    el.innerHTML = `
      <div class="tk-top">
        <form class="tk-add">
          <span class="tk-add-ic">${Icon('plus')}</span>
          <input placeholder="Add a task…  try “Ship v2 !high tomorrow”" maxlength="300" spellcheck="false">
          <button type="button" class="tk-prio-btn" title="Priority">${Icon('flag')}</button>
          <label class="tk-date-btn" title="Due date">${Icon('calendar')}<input type="date"></label>
        </form>
        <div class="seg tk-views">
          <button data-v="list" class="on">${Icon('list')}<span>List</span></button>
          <button data-v="board">${Icon('board')}<span>Board</span></button>
          <button data-v="cal">${Icon('calendar')}<span>Calendar</span></button>
          ${compact ? '' : `<button data-v="notes">${Icon('note')}<span>Notes</span></button>`}
        </div>
      </div>
      <div class="tk-filters">
        <button data-f="all" class="on">All</button><button data-f="today">Today</button><button data-f="upcoming">Upcoming</button><button data-f="overdue">Overdue</button><button data-f="done">Done</button>
        <span class="tk-chip-due"></span>
        <button class="tk-clear" title="Remove completed tasks">Clear done</button>
      </div>
      <div class="tk-body"></div>`;
    const body = el.querySelector('.tk-body');
    const form = el.querySelector('.tk-add');
    const input = form.querySelector('input:not([type=date])');
    const dateInput = form.querySelector('input[type=date]');
    const prioBtn = form.querySelector('.tk-prio-btn');
    let data = { tasks: [], notes: '' };
    let view = 'list', filter = 'all';
    let newPrio = 0;
    let calMonth = new Date(); calMonth.setDate(1);
    let calSel = today();
    let calWeek = false;

    const setPrio = (p) => {
      newPrio = p;
      prioBtn.style.color = p ? PRIO[p].color : '';
      prioBtn.title = 'Priority: ' + PRIO[p].label;
    };
    prioBtn.addEventListener('click', () => setPrio((newPrio + 1) % 4));
    dateInput.addEventListener('change', () => form.querySelector('.tk-date-btn').classList.toggle('set', !!dateInput.value));
    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      const q = parseQuick(input.value);
      if (!q.title) return;
      const due = dateInput.value || q.due || (view === 'cal' ? calSel : null);
      await hd.taskSave({ title: q.title, priority: newPrio || q.priority, due });
      input.value = '';
      dateInput.value = '';
      form.querySelector('.tk-date-btn').classList.remove('set');
      setPrio(0);
      form.classList.remove('pop'); void form.offsetWidth; form.classList.add('pop');
    });

    el.querySelectorAll('.tk-views button').forEach((b) => b.addEventListener('click', () => {
      view = b.dataset.v;
      el.querySelectorAll('.tk-views button').forEach((x) => x.classList.toggle('on', x === b));
      el.classList.toggle('v-notes', view === 'notes');
      render(true);
    }));
    el.querySelectorAll('.tk-filters [data-f]').forEach((b) => b.addEventListener('click', () => {
      filter = b.dataset.f;
      el.querySelectorAll('.tk-filters [data-f]').forEach((x) => x.classList.toggle('on', x === b));
      render(true);
    }));
    el.querySelector('.tk-clear').addEventListener('click', () => hd.tasksClearDone());

    function filtered() {
      const t = today();
      const list = data.tasks.filter((x) => {
        if (filter === 'done') return x.status === 'done';
        if (filter === 'all') return true;
        if (x.status === 'done') return false;
        if (filter === 'today') return x.due && x.due <= t;
        if (filter === 'upcoming') return x.due && x.due > t;
        if (filter === 'overdue') return x.due && x.due < t;
        return true;
      });
      const rank = (x) => (x.status === 'done' ? 2 : 0);
      return list.sort((a, b) => rank(a) - rank(b) || (b.priority - a.priority) || ((a.due || '9999') < (b.due || '9999') ? -1 : (a.due || '9999') > (b.due || '9999') ? 1 : 0));
    }

    function taskRow(x, i) {
      const t = today();
      const overdue = x.due && x.due < t && x.status !== 'done';
      const row = h(`
        <div class="tk-row ${x.status === 'done' ? 'done' : ''} ${x.status === 'doing' ? 'doing' : ''}" style="--i:${i}" draggable="${view === 'board'}" data-id="${x.id}">
          <button class="tk-check" title="${x.status === 'done' ? 'Mark as not done' : 'Complete'}"><svg viewBox="0 0 24 24"><path d="m6 12.5 4 4 8-9"/></svg></button>
          <div class="tk-main">
            <div class="tk-title" title="Double-click to rename">${esc(x.title)}</div>
            <div class="tk-meta">
              ${x.priority ? `<span class="tk-flag" style="--pc:${PRIO[x.priority].color}">${Icon('flag')}${PRIO[x.priority].label}</span>` : ''}
              ${x.due ? `<span class="tk-due ${overdue ? 'over' : ''} ${x.due === t ? 'today' : ''}">${Icon('calendar')}${dueLabel(x.due)}</span>` : ''}
              ${x.status === 'doing' ? `<span class="tk-doing">In progress</span>` : ''}
            </div>
          </div>
          <div class="tk-acts">
            ${x.status !== 'done' ? `<button class="tk-focus" title="Focus on this task">${Icon('timer')}</button>` : ''}
            <button class="tk-prio" title="Change priority">${Icon('flag')}</button>
            <button class="tk-del" title="Delete">${Icon('trash')}</button>
          </div>
        </div>`);
      row.querySelector('.tk-check').addEventListener('click', (e) => {
        e.stopPropagation();
        row.classList.add('checking');
        setTimeout(() => hd.taskSave({ id: x.id, status: x.status === 'done' ? 'todo' : 'done' }), 260);
      });
      row.querySelector('.tk-del').addEventListener('click', (e) => {
        e.stopPropagation();
        row.classList.add('gone');
        setTimeout(() => hd.taskDelete(x.id), 260);
      });
      row.querySelector('.tk-prio').addEventListener('click', (e) => { e.stopPropagation(); hd.taskSave({ id: x.id, priority: (x.priority + 1) % 4 }); });
      row.querySelector('.tk-focus')?.addEventListener('click', (e) => {
        e.stopPropagation();
        hd.focusStart({ mode: 'pomodoro', taskId: x.id });
        opts.onFocus && opts.onFocus();
      });
      const title = row.querySelector('.tk-title');
      title.addEventListener('dblclick', () => {
        title.contentEditable = 'true';
        title.focus();
        document.getSelection().selectAllChildren(title);
      });
      title.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') { e.preventDefault(); title.blur(); }
        if (e.key === 'Escape') { title.textContent = x.title; title.blur(); }
        e.stopPropagation();
      });
      title.addEventListener('blur', () => {
        title.contentEditable = 'false';
        const v = title.textContent.trim();
        if (v && v !== x.title) hd.taskSave({ id: x.id, title: v });
        else title.textContent = x.title;
      });
      row.addEventListener('dragstart', (e) => { e.dataTransfer.setData('text/hd-task', x.id); row.classList.add('dragging'); });
      row.addEventListener('dragend', () => row.classList.remove('dragging'));
      return row;
    }

    function renderList() {
      const list = filtered();
      const wrap = h('<div class="tk-list"></div>');
      if (!list.length) wrap.appendChild(h(`<div class="tk-empty">${Icon('check')}<b>${filter === 'done' ? 'Nothing completed yet' : 'All clear'}</b><span>${filter === 'done' ? 'Completed tasks show up here.' : 'Add a task above. Press Enter to save.'}</span></div>`));
      list.forEach((x, i) => wrap.appendChild(taskRow(x, i)));
      return wrap;
    }

    function renderBoard() {
      const wrap = h('<div class="tk-board"></div>');
      for (const [status, label] of [['todo', 'To do'], ['doing', 'Doing'], ['done', 'Done']]) {
        const items = data.tasks.filter((x) => x.status === status);
        const col = h(`<div class="tk-col" data-s="${status}"><div class="tk-col-h"><i></i>${label}<span>${items.length}</span></div><div class="tk-col-b"></div></div>`);
        const b = col.querySelector('.tk-col-b');
        items.sort((a, b2) => b2.priority - a.priority).forEach((x, i) => b.appendChild(taskRow(x, i)));
        if (!items.length) b.appendChild(h('<div class="tk-col-empty">Drop tasks here</div>'));
        col.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('text/hd-task')) { e.preventDefault(); col.classList.add('over'); } });
        col.addEventListener('dragleave', () => col.classList.remove('over'));
        col.addEventListener('drop', (e) => {
          col.classList.remove('over');
          const id = e.dataTransfer.getData('text/hd-task');
          if (id) hd.taskSave({ id, status });
        });
        wrap.appendChild(col);
      }
      return wrap;
    }

    function renderCalendar() {
      const wrap = h(`
        <div class="tk-cal ${calWeek ? 'week' : ''}">
          <div class="tk-cal-h">
            <button class="ib prev">${Icon('left')}</button>
            <b></b>
            <button class="ib next">${Icon('right')}</button>
            <button class="tk-today">Today</button>
            <div class="seg mini"><button data-w="0" class="${calWeek ? '' : 'on'}">Month</button><button data-w="1" class="${calWeek ? 'on' : ''}">Week</button></div>
          </div>
          <div class="tk-cal-dow">${DAYS.map((d) => `<span>${d}</span>`).join('')}</div>
          <div class="tk-cal-grid"></div>
          <div class="tk-cal-day"></div>
        </div>`);
      const grid = wrap.querySelector('.tk-cal-grid');
      const byDay = {};
      for (const x of data.tasks) if (x.due) (byDay[x.due] = byDay[x.due] || []).push(x);
      let start;
      if (calWeek) {
        const s = parseYmd(calSel);
        start = addDays(s, -((s.getDay() + 6) % 7));
        wrap.querySelector('.tk-cal-h b').textContent = `${start.toLocaleDateString('en-US', { month: 'short', day: 'numeric' })} – ${addDays(start, 6).toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' })}`;
      } else {
        wrap.querySelector('.tk-cal-h b').textContent = `${MONTHS[calMonth.getMonth()]} ${calMonth.getFullYear()}`;
        start = addDays(calMonth, -((calMonth.getDay() + 6) % 7));
      }
      const cells = calWeek ? 7 : 42;
      const t = today();
      for (let i = 0; i < cells; i++) {
        const d = addDays(start, i);
        const key = ymd(d);
        const list = byDay[key] || [];
        const open = list.filter((x) => x.status !== 'done');
        const cell = h(`<button class="tk-cell ${key === t ? 'is-today' : ''} ${key === calSel ? 'sel' : ''} ${!calWeek && d.getMonth() !== calMonth.getMonth() ? 'out' : ''}" style="--i:${i}">
          <span class="n">${d.getDate()}</span>
          <span class="dots">${list.slice(0, 4).map((x) => `<i style="background:${x.status === 'done' ? 'rgba(255,255,255,.25)' : x.priority ? PRIO[x.priority].color : 'var(--accent)'}"></i>`).join('')}</span>
          ${calWeek || !compact ? `<span class="chips">${open.slice(0, calWeek ? 6 : 2).map((x) => `<em>${esc(x.title)}</em>`).join('')}${open.length > (calWeek ? 6 : 2) ? `<em class="more">+${open.length - (calWeek ? 6 : 2)}</em>` : ''}</span>` : ''}
        </button>`);
        cell.addEventListener('click', () => { calSel = key; render(); });
        cell.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('text/hd-task')) { e.preventDefault(); cell.classList.add('over'); } });
        cell.addEventListener('dragleave', () => cell.classList.remove('over'));
        cell.addEventListener('drop', (e) => { const id = e.dataTransfer.getData('text/hd-task'); if (id) hd.taskSave({ id, due: key }); });
        grid.appendChild(cell);
      }
      const day = wrap.querySelector('.tk-cal-day');
      const sel = parseYmd(calSel);
      day.appendChild(h(`<div class="tk-cal-day-h">${sel.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' })}<span>${(byDay[calSel] || []).length} tasks</span></div>`));
      const dl = byDay[calSel] || [];
      if (!dl.length) day.appendChild(h('<div class="tk-cal-none">Nothing due. Type above to add a task for this day.</div>'));
      dl.forEach((x, i) => day.appendChild(taskRow(x, i)));
      wrap.querySelector('.prev').addEventListener('click', () => {
        if (calWeek) calSel = ymd(addDays(parseYmd(calSel), -7));
        else calMonth = new Date(calMonth.getFullYear(), calMonth.getMonth() - 1, 1);
        render(true);
      });
      wrap.querySelector('.next').addEventListener('click', () => {
        if (calWeek) calSel = ymd(addDays(parseYmd(calSel), 7));
        else calMonth = new Date(calMonth.getFullYear(), calMonth.getMonth() + 1, 1);
        render(true);
      });
      wrap.querySelector('.tk-today').addEventListener('click', () => { calSel = today(); calMonth = new Date(); calMonth.setDate(1); render(true); });
      wrap.querySelectorAll('[data-w]').forEach((b) => b.addEventListener('click', () => { calWeek = b.dataset.w === '1'; if (!calWeek) { calMonth = parseYmd(calSel); calMonth.setDate(1); } render(true); }));
      return wrap;
    }

    let notesTimer;
    function renderNotes() {
      const wrap = h(`<div class="tk-notes"><textarea spellcheck="false" placeholder="Quick notes. Saved as you type."></textarea><div class="tk-notes-f"><span class="saved">Saved</span></div></div>`);
      const ta = wrap.querySelector('textarea');
      ta.value = data.notes || '';
      ta.addEventListener('input', () => {
        wrap.querySelector('.saved').textContent = 'Saving…';
        clearTimeout(notesTimer);
        notesTimer = setTimeout(async () => { await hd.notesSave(ta.value); wrap.querySelector('.saved').textContent = 'Saved'; }, 500);
      });
      ta.addEventListener('keydown', (e) => e.stopPropagation());
      return wrap;
    }

    function render(animate) {
      if (view === 'notes' && body.querySelector('.tk-notes textarea') === document.activeElement) return;
      const scroll = body.firstElementChild?.scrollTop || 0;
      body.innerHTML = '';
      const node = view === 'board' ? renderBoard() : view === 'cal' ? renderCalendar() : view === 'notes' ? renderNotes() : renderList();
      if (!animate) node.classList.add('no-anim');
      body.appendChild(node);
      node.scrollTop = scroll;
      el.querySelector('.tk-filters').classList.toggle('hide', view !== 'list');
      const due = data.tasks.filter((x) => x.status !== 'done' && x.due && x.due <= today()).length;
      el.querySelector('.tk-chip-due').textContent = due ? `${due} due today` : '';
      opts.onChange && opts.onChange(data);
    }

    hd.onTasks((d) => { data = d; render(false); });
    hd.tasks().then((d) => { data = d; render(true); });
    return { el, focusInput: () => input.focus(), data: () => data };
  }

  function focus(el, opts = {}) {
    const compact = !!opts.compact;
    el.classList.add('fc');
    if (compact) el.classList.add('compact');
    const R = 54, C = 2 * Math.PI * R;
    el.innerHTML = `
      <div class="fc-ring">
        <svg viewBox="0 0 128 128"><circle class="bg" cx="64" cy="64" r="${R}"/><circle class="fg" cx="64" cy="64" r="${R}" stroke-dasharray="${C}" stroke-dashoffset="0"/></svg>
        <div class="fc-center">
          <div class="fc-phase">Ready</div>
          <div class="fc-time">25:00</div>
          <div class="fc-task"></div>
        </div>
      </div>
      <div class="fc-side">
        <div class="seg fc-modes"><button data-m="pomodoro" class="on">Pomodoro</button><button data-m="countdown">Timer</button><button data-m="stopwatch">Stopwatch</button></div>
        <div class="fc-opts">
          <div class="fc-task-pick"><span>${Icon('flag')}</span><select><option value="">No task</option></select></div>
          <div class="fc-presets">${[5, 10, 15, 25, 45, 60].map((m) => `<button data-min="${m}">${m}m</button>`).join('')}<input type="number" min="1" max="600" placeholder="min"></div>
        </div>
        <div class="fc-ctrl">
          <button class="fc-btn main" data-a="start">${Icon('play')}<span>Start</span></button>
          <button class="fc-btn" data-a="skip" title="Skip to the next phase">${Icon('skip')}</button>
          <button class="fc-btn" data-a="stop" title="Stop">${Icon('stop')}</button>
        </div>
        <div class="fc-stats"><div><b class="fc-min">0</b><span>min focused today</span></div><div><b class="fc-ses">0</b><span>sessions</span></div><div class="fc-cycle"></div></div>
      </div>`;
    const q = (s) => el.querySelector(s);
    let mode = 'pomodoro', minutes = 10, f = null;
    const select = q('select');

    el.querySelectorAll('.fc-modes button').forEach((b) => b.addEventListener('click', () => {
      if (f && f.mode !== 'idle') return;
      mode = b.dataset.m;
      el.querySelectorAll('.fc-modes button').forEach((x) => x.classList.toggle('on', x === b));
      draw();
    }));
    el.querySelectorAll('.fc-presets [data-min]').forEach((b) => b.addEventListener('click', () => {
      minutes = Number(b.dataset.min);
      el.querySelectorAll('.fc-presets [data-min]').forEach((x) => x.classList.toggle('on', x === b));
      q('.fc-presets input').value = '';
      draw();
    }));
    q('.fc-presets input').addEventListener('input', (e) => { const v = Number(e.target.value); if (v > 0) { minutes = v; el.querySelectorAll('.fc-presets [data-min]').forEach((x) => x.classList.remove('on')); draw(); } });
    q('.fc-presets input').addEventListener('keydown', (e) => e.stopPropagation());
    el.querySelector('[data-min="10"]').classList.add('on');

    el.querySelectorAll('.fc-btn').forEach((b) => b.addEventListener('click', async () => {
      b.classList.remove('tap'); void b.offsetWidth; b.classList.add('tap');
      const a = b.dataset.a;
      if (a === 'start') {
        if (!f || f.mode === 'idle') f = await hd.focusStart({ mode, minutes, taskId: select.value || null });
        else if (f.running) f = await hd.focusPause();
        else f = await hd.focusResume();
      } else if (a === 'stop') f = await hd.focusStop();
      else if (a === 'skip') f = await hd.focusSkip();
      draw();
    }));

    function fmt(ms) {
      const s = Math.max(0, Math.round(ms / 1000));
      const hh = Math.floor(s / 3600), mm = Math.floor((s % 3600) / 60), ss = s % 60;
      return hh ? `${hh}:${pad(mm)}:${pad(ss)}` : `${pad(mm)}:${pad(ss)}`;
    }
    function draw() {
      const active = f && f.mode !== 'idle';
      const m = active ? f.mode : mode;
      const cfg = (f && f.cfg) || { work: 25, short: 5, long: 15, every: 4 };
      let time, pct = 0, phase;
      if (active) {
        if (f.mode === 'stopwatch') { time = fmt(f.elapsed); pct = (f.elapsed % 60000) / 60000; phase = 'Stopwatch'; }
        else { time = fmt(f.remaining); pct = f.total ? 1 - f.remaining / f.total : 0; phase = f.mode === 'countdown' ? 'Timer' : f.phase === 'work' ? 'Focus' : f.phase === 'long' ? 'Long break' : 'Short break'; }
        if (!f.running) phase += ' · paused';
      } else {
        time = m === 'pomodoro' ? fmt(cfg.work * 60000) : m === 'countdown' ? fmt(minutes * 60000) : '00:00';
        phase = 'Ready';
      }
      el.classList.toggle('running', !!(active && f.running));
      el.classList.toggle('active', !!active);
      el.classList.toggle('brk', !!(active && f.mode === 'pomodoro' && f.phase !== 'work'));
      el.dataset.mode = m;
      q('.fc-time').textContent = time;
      q('.fc-phase').textContent = phase;
      q('.fc-task').textContent = active && f.taskTitle ? f.taskTitle : '';
      q('.fc-ring .fg').style.strokeDashoffset = String(C * (1 - pct));
      const main = q('[data-a=start]');
      main.innerHTML = active && f.running ? `${Icon('pause')}<span>Pause</span>` : active ? `${Icon('play')}<span>Resume</span>` : `${Icon('play')}<span>Start</span>`;
      q('[data-a=skip]').disabled = !(active && f.mode === 'pomodoro');
      q('[data-a=stop]').disabled = !active;
      el.querySelectorAll('.fc-modes button').forEach((x) => x.classList.toggle('on', x.dataset.m === m));
      q('.fc-modes').classList.toggle('locked', !!active);
      q('.fc-presets').classList.toggle('hide', m !== 'countdown' || !!active);
      q('.fc-task-pick').classList.toggle('hide', m === 'countdown' || !!active);
      if (f && f.today) { q('.fc-min').textContent = f.today.minutes; q('.fc-ses').textContent = f.today.sessions; }
      const every = cfg.every || 4;
      q('.fc-cycle').innerHTML = m === 'pomodoro' ? Array.from({ length: every }, (_, i) => `<i class="${active && f.cycle % every > i ? 'on' : ''} ${active && f.phase === 'work' && f.cycle % every === i ? 'cur' : ''}"></i>`).join('') : '';
    }
    function fillTasks(d) {
      const cur = select.value;
      select.innerHTML = '<option value="">No task</option>' + d.tasks.filter((t) => t.status !== 'done').map((t) => `<option value="${t.id}">${esc(t.title)}</option>`).join('');
      select.value = cur;
    }
    hd.onFocus((s) => { f = s; draw(); });
    hd.focus().then((s) => { f = s; draw(); });
    hd.onTasks(fillTasks);
    hd.tasks().then(fillTasks);
    return { el };
  }

  function shelf(el, opts = {}) {
    el.classList.add('sh');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = `
      <div class="sh-head"><span class="sh-count"></span><button class="sh-add">${Icon('plus')}Add files</button><button class="sh-clear">Clear</button></div>
      <div class="sh-grid"></div>
      <div class="sh-qr"><div class="sh-qr-card"><img alt="QR code"><b></b><span class="sh-qr-url"></span><p></p><button class="pill-btn">Done</button></div></div>`;
    const grid = el.querySelector('.sh-grid');
    el.querySelector('.sh-add').addEventListener('click', (e) => { e.stopPropagation(); hd.shelfPick(); });
    el.querySelector('.sh-clear').addEventListener('click', (e) => { e.stopPropagation(); hd.shelfClear(); });
    const qr = el.querySelector('.sh-qr');
    qr.querySelector('button').addEventListener('click', (e) => { e.stopPropagation(); qr.classList.remove('show'); });

    el.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('Files')) { e.preventDefault(); el.classList.add('over'); } });
    el.addEventListener('dragleave', (e) => { if (!el.contains(e.relatedTarget)) el.classList.remove('over'); });
    el.addEventListener('drop', (e) => {
      el.classList.remove('over');
      const paths = Array.from(e.dataTransfer.files || []).map(hd.pathOf).filter(Boolean);
      if (paths.length) { e.preventDefault(); hd.shelfAdd(paths); }
    });

    function render(items) {
      el.querySelector('.sh-count').textContent = items.length ? `${items.length} item${items.length > 1 ? 's' : ''}` : 'Shelf';
      el.querySelector('.sh-clear').disabled = !items.length;
      grid.innerHTML = '';
      if (!items.length) {
        grid.appendChild(h(`<div class="sh-empty"><div class="sh-drop-ic">${Icon('drop')}</div><b>Drop files here</b><span>Drag anything onto the notch to keep it close. Drag it back out when you need it.</span></div>`));
        return;
      }
      items.forEach((it, i) => {
        const card = h(`
          <div class="sh-item ${it.exists ? '' : 'missing'}" draggable="true" style="--i:${i}" title="${esc(it.path)}">
            <div class="sh-icon">${it.icon ? `<img src="${it.icon}" alt="">` : Icon(it.isDir ? 'folder' : 'note')}</div>
            <div class="sh-name">${esc(it.name)}</div>
            <div class="sh-size">${it.exists ? (it.isDir ? 'Folder' : fmtBytes(it.size)) : 'Missing'}</div>
            <div class="sh-acts">
              <button data-a="open" title="Open">${Icon('external')}</button>
              <button data-a="reveal" title="Show in folder">${Icon('folder')}</button>
              ${it.isDir ? '' : `<button data-a="qr" title="Send to phone (QR)">${Icon('qr')}</button>`}
              <button data-a="remove" title="Remove from shelf">${Icon('x')}</button>
            </div>
          </div>`);
        card.addEventListener('dragstart', (e) => { e.preventDefault(); hd.shelfDrag([it.id]); });
        card.addEventListener('dblclick', () => hd.shelfOpen(it.id));
        card.querySelectorAll('[data-a]').forEach((b) => b.addEventListener('click', async (e) => {
          e.stopPropagation();
          const a = b.dataset.a;
          if (a === 'open') hd.shelfOpen(it.id);
          if (a === 'reveal') hd.shelfReveal(it.id);
          if (a === 'remove') { card.classList.add('gone'); setTimeout(() => hd.shelfRemove(it.id), 220); }
          if (a === 'qr') {
            const r = await hd.shelfQr(it.id);
            if (r.error) { qr.querySelector('b').textContent = 'Could not share'; qr.querySelector('p').textContent = r.error; qr.querySelector('img').removeAttribute('src'); qr.querySelector('.sh-qr-url').textContent = ''; }
            else {
              qr.querySelector('img').src = r.qr;
              qr.querySelector('b').textContent = r.name;
              qr.querySelector('.sh-qr-url').textContent = r.url;
              qr.querySelector('p').textContent = `Scan with your phone's camera. Your phone must be on the same Wi-Fi. The link works for ${r.minutes} minutes.`;
            }
            qr.classList.add('show');
          }
        }));
        grid.appendChild(card);
      });
    }
    hd.onShelf(render);
    hd.shelf().then(render);
    return { el };
  }

  function clipboard(el, opts = {}) {
    el.classList.add('cb');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = `
      <div class="cb-head">
        <label class="search">${Icon('search')}<input placeholder="Search clipboard…" spellcheck="false"></label>
        <button class="ib cb-pause" title="Pause recording">${Icon('pause')}</button>
        <button class="ib cb-clear" title="Clear history (keeps pinned)">${Icon('trash')}</button>
      </div>
      <div class="cb-list"></div>`;
    const list = el.querySelector('.cb-list');
    const input = el.querySelector('input');
    let data = { items: [], paused: false };
    input.addEventListener('input', render);
    input.addEventListener('keydown', (e) => e.stopPropagation());
    el.querySelector('.cb-pause').addEventListener('click', (e) => { e.stopPropagation(); hd.clipPause(); });
    el.querySelector('.cb-clear').addEventListener('click', (e) => { e.stopPropagation(); hd.clipClear(); });

    function render() {
      const term = input.value.trim().toLowerCase();
      const pause = el.querySelector('.cb-pause');
      pause.classList.toggle('on', data.paused);
      pause.innerHTML = Icon(data.paused ? 'play' : 'pause');
      pause.title = data.paused ? 'Resume recording' : 'Pause recording';
      const items = data.items.filter((x) => !term || (x.text || '').toLowerCase().includes(term)).sort((a, b) => (b.pinned - a.pinned) || b.at - a.at);
      list.innerHTML = '';
      if (data.paused) list.appendChild(h(`<div class="cb-paused">${Icon('pause')}Recording is paused. New copies are not saved.</div>`));
      if (!items.length) {
        list.appendChild(h(`<div class="cb-empty">${Icon('clipboard')}<b>${term ? 'No matches' : 'Nothing copied yet'}</b><span>${term ? 'Try a different search.' : 'Everything you copy appears here. Click an item to copy it again.'}</span></div>`));
        return;
      }
      items.slice(0, opts.limit || 200).forEach((it, i) => {
        const row = h(`
          <div class="cb-item ${it.pinned ? 'pinned' : ''} t-${it.type}" style="--i:${Math.min(i, 12)}">
            <div class="cb-ic">${it.type === 'image' ? `<img src="${it.thumb}" alt="">` : Icon(it.type === 'link' ? 'link' : 'text')}</div>
            <div class="cb-txt">${it.type === 'image' ? `<b>Image</b><span>${it.w} × ${it.h}</span>` : `<b data-raw>${esc(it.text.slice(0, 400))}</b>`}<small>${ago(it.at)}${it.pinned ? ' · pinned' : ''}</small></div>
            <div class="cb-acts">
              <button data-a="pin" title="${it.pinned ? 'Unpin' : 'Pin'}" class="${it.pinned ? 'on' : ''}">${Icon('pin')}</button>
              <button data-a="del" title="Delete">${Icon('x')}</button>
            </div>
            <span class="cb-copied">${Icon('check')}Copied</span>
          </div>`);
        row.addEventListener('click', async () => {
          if (await hd.clipCopy(it.id)) {
            row.classList.add('copied');
            setTimeout(() => row.classList.remove('copied'), 900);
            opts.onCopy && opts.onCopy(it);
          }
        });
        row.querySelector('[data-a=pin]').addEventListener('click', (e) => { e.stopPropagation(); hd.clipPin(it.id); });
        row.querySelector('[data-a=del]').addEventListener('click', (e) => { e.stopPropagation(); row.classList.add('gone'); setTimeout(() => hd.clipDelete(it.id), 200); });
        list.appendChild(row);
      });
    }
    hd.onClips((d) => { data = d; render(); });
    hd.clips().then((d) => { data = d; render(); });
    return { el, focusInput: () => input.focus() };
  }

  function launcher(el, opts = {}) {
    el.classList.add('ln');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = `
      <div class="ln-sec"><div class="ln-h">Links <span>Sites you open all the time</span></div><div class="ln-links"></div></div>
      <div class="ln-sec"><div class="ln-h">Apps <span>Drop an .exe or shortcut here to pin it</span><button class="ln-add">${Icon('plus')}Add app</button></div><div class="ln-apps"></div></div>
      <div class="ln-pick"><div class="ln-pick-card">
        <div class="ln-pick-head"><label class="search">${Icon('search')}<input placeholder="Search installed apps…" spellcheck="false"></label><button class="ln-browse">${Icon('folder')}Browse…</button><button class="ib ln-pick-x" title="Close">${Icon('x')}</button></div>
        <div class="ln-pick-list"></div>
        <div class="ln-pick-foot"><span class="ln-pick-n"></span><button class="pill-btn ln-pick-ok" disabled>Add</button></div>
      </div></div>
      ${opts.commands === false ? '' : '<div class="ln-sec"><div class="ln-h">Commands <span>Run in a terminal or in the background</span></div><div class="ln-cmds"></div></div>'}`;
    const apps = el.querySelector('.ln-apps');
    const pick = el.querySelector('.ln-pick');
    if (!opts.compact) document.body.appendChild(pick);
    const pickList = pick.querySelector('.ln-pick-list');
    const pickInput = pick.querySelector('input');
    const pickOk = pick.querySelector('.ln-pick-ok');
    let installed = null;
    const chosen = new Set();
    const closePick = () => { pick.classList.remove('show'); chosen.clear(); };
    function renderPick() {
      const term = pickInput.value.trim().toLowerCase();
      pickList.innerHTML = '';
      if (!installed) { pickList.appendChild(h(`<div class="ln-pick-empty"><span class="spin"></span>Finding installed apps…</div>`)); return updateFoot(); }
      const rows = installed.filter((a) => !term || a.name.toLowerCase().includes(term));
      if (!rows.length) pickList.appendChild(h(`<div class="ln-pick-empty">No apps match “${esc(term)}”. Use Browse… to pick any program.</div>`));
      rows.slice(0, 250).forEach((a) => {
        const row = h(`<button class="ln-pick-row ${chosen.has(a.target) ? 'on' : ''}"><span class="ln-pick-ic">${a.icon ? `<img src="${a.icon}" alt="">` : Icon('app')}</span><span class="ln-pick-nm">${esc(a.name)}</span><span class="ln-pick-ck">${Icon('check')}</span></button>`);
        row.addEventListener('click', (e) => {
          e.stopPropagation();
          chosen.has(a.target) ? chosen.delete(a.target) : chosen.add(a.target);
          row.classList.toggle('on', chosen.has(a.target));
          updateFoot();
        });
        row.addEventListener('dblclick', (e) => { e.stopPropagation(); chosen.add(a.target); addChosen(); });
        pickList.appendChild(row);
      });
      updateFoot();
    }
    function updateFoot() {
      pick.querySelector('.ln-pick-n').textContent = chosen.size ? `${chosen.size} selected` : installed ? `${installed.length} apps` : '';
      pickOk.disabled = !chosen.size;
      pickOk.textContent = chosen.size > 1 ? `Add ${chosen.size} apps` : 'Add';
    }
    async function addChosen() {
      const entries = (installed || []).filter((a) => chosen.has(a.target)).map((a) => ({ name: a.name, target: a.target }));
      closePick();
      if (entries.length) await hd.appPinInstalled(entries);
    }
    el.querySelector('.ln-add').addEventListener('click', (e) => {
      e.stopPropagation();
      chosen.clear();
      pickInput.value = '';
      pick.classList.add('show');
      renderPick();
      setTimeout(() => pickInput.focus(), 50);
      hd.appsInstalled().then((list) => { installed = list || []; renderPick(); });
    });
    pickInput.addEventListener('input', renderPick);
    pickInput.addEventListener('keydown', (e) => { e.stopPropagation(); if (e.key === 'Escape') closePick(); if (e.key === 'Enter' && chosen.size) addChosen(); });
    pick.querySelector('.ln-pick-x').addEventListener('click', (e) => { e.stopPropagation(); closePick(); });
    pick.addEventListener('click', (e) => { if (e.target === pick) { e.stopPropagation(); closePick(); } });
    pickOk.addEventListener('click', (e) => { e.stopPropagation(); addChosen(); });
    pick.querySelector('.ln-browse').addEventListener('click', async (e) => { e.stopPropagation(); closePick(); await hd.appBrowse(); });
    el.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('Files')) { e.preventDefault(); el.classList.add('over'); } });
    el.addEventListener('dragleave', (e) => { if (!el.contains(e.relatedTarget)) el.classList.remove('over'); });
    el.addEventListener('drop', (e) => { el.classList.remove('over'); const p = Array.from(e.dataTransfer.files || []).map(hd.pathOf).filter(Boolean); if (p.length) { e.preventDefault(); hd.appPin(p); } });

    // Keep the full-size app manager independent from the island layout.
    let updateDock = () => {};
    if (opts.compact) {
      const [sites, library, actions] = el.querySelectorAll('.ln-sec');
      sites.classList.add('dock-links');
      library.classList.add('dock-apps');
      actions.classList.add('dock-actions');
      library.querySelector('.ln-h').firstChild.textContent = 'Applications';
      library.querySelector('.ln-h span').textContent = 'Drop a shortcut to pin';
      sites.querySelector('.ln-h').textContent = 'Quick links';
      const addSite = h(`<button class="ln-add" aria-label="Add link" title="Add link">${Icon('plus')}</button>`);
      sites.querySelector('.ln-h').append(addSite);
      addSite.onclick = () => {
        linksBox.querySelector('.ln-plus')?.click();
        linksBox.querySelector('input')?.focus();
        linksBox.querySelector('input')?.scrollIntoView({block:'nearest'});
      };
      actions.querySelector('.ln-h').textContent = 'Commands';
      const all = h('<button class="dock-more"></button>');
      actions.querySelector('.ln-h').append(all);
      const search = h(`<label class="dock-search">${Icon('search')}<input id="dockFind" placeholder="Search apps, links and commands" aria-label="Search apps, links and commands" spellcheck="false" autocomplete="off"><kbd>/</kbd><button type="button" aria-label="Clear search" hidden>${Icon('x')}</button></label>`);
      el.prepend(search);
      const empty = h('<div class="dock-empty" role="status">No matches. Try another name.</div>');
      el.append(empty);
      const query = search.querySelector('input');
      const clear = search.querySelector('button');
      let expanded = false;
      updateDock = () => {
        const term = query.value.trim().toLowerCase();
        clear.hidden = !query.value;
        search.querySelector('kbd').hidden = !!query.value;
        el.classList.toggle('filtering', !!term);
        let count = 0;
        for (const [section, selector] of [[library,'.ln-app'],[sites,'.ln-links > button'],[actions,'.cmd']]) {
          let n = 0;
          for (const item of section.querySelectorAll(selector)) {
            const text = (item.querySelector('.nm,.ln-nm') || item).textContent + ' ' + item.title;
            const match = !term || text.toLowerCase().includes(term);
            item.hidden = !match || (section === actions && !term && !expanded && n >= 3);
            if (match) n++;
          }
          count += n;
          section.hidden = !n && (!!term || section === actions);
          if (section === actions) {
            all.hidden = !!term || n <= 3;
            all.textContent = expanded ? 'Show less' : 'View all (' + n + ')';
            all.setAttribute('aria-expanded', String(expanded));
          }
        }
        empty.hidden = !term || !!count;
      };
      const reset = () => {
        query.value = ''; expanded = false; closePick(); updateDock();
        for (const node of el.querySelectorAll('.ln-apps,.ln-links,.ln-cmds')) node.scrollTop = 0;
      };
      el.addEventListener('dock-reset',reset);
      all.onclick = () => { expanded = !expanded; updateDock(); el.querySelector('.ln-cmds').scrollTop = 0; };
      query.oninput = updateDock;
      clear.onclick = () => { reset(); query.focus(); };
      query.onkeydown = e => {
        if (e.isComposing) return;
        if (e.key === 'Escape' && query.value) { e.preventDefault(); e.stopPropagation(); reset(); }
        if (e.key === 'Enter' && query.value.trim()) {
          e.preventDefault();
          const matches = el.querySelectorAll('.ln-app:not([hidden]),.ln-links > button:not([hidden]),.cmd:not([hidden])');
          if (matches.length === 1 && !matches[0].matches('.cmd')) matches[0].click();
          else matches[0]?.focus();
        }
      };
    }
    function renderApps(d) {
      apps.innerHTML = '';
      d.apps.forEach((a, i) => {
        const b = h(`<button class="ln-app ${a.exists === false ? 'missing' : ''}" style="--i:${i}" title="${esc(a.name)}">
          <span class="ln-ic">${a.icon ? `<img src="${a.icon}" alt="">` : Icon(a.glyph || 'app')}</span><span class="ln-nm">${esc(a.name)}</span>
          <span class="ln-x" title="${a.builtin ? 'Hide' : 'Unpin'}">${Icon('x')}</span></button>`);
        b.addEventListener('click', (e) => {
          if (e.target.closest('.ln-x')) { e.stopPropagation(); hd.appRemove(a.id); return; }
          b.classList.remove('tap'); void b.offsetWidth; b.classList.add('tap');
          hd.appLaunch(a.id);
          opts.onLaunch && opts.onLaunch();
        });
        apps.appendChild(b);
      });
      if (d.hiddenCount) {
        const r = h(`<button class="ln-restore">Show ${d.hiddenCount} hidden</button>`);
        r.addEventListener('click', (e) => { e.stopPropagation(); hd.appsRestore(); });
        apps.appendChild(r);
      }
      updateDock();
    }
    function renderCmds(state) {
      const box = el.querySelector('.ln-cmds');
      if (!box) return;
      box.innerHTML = '';
      state.commands.forEach((c, i) => {
        const b = h(`<button class="cmd" style="--i:${i};--c:${esc(c.color || '#9d7bff')}" title="${esc(c.cmd)}"><span class="ic">${Icon(c.icon)}</span><span class="nm">${esc(c.name)}</span><span class="md">${c.mode === 'silent' ? 'background' : 'terminal'}</span></button>`);
        b.addEventListener('click', (e) => {
          e.stopPropagation();
          b.classList.remove('fired'); void b.offsetWidth; b.classList.add('fired');
          hd.run(c.id);
        });
        box.appendChild(b);
      });
      updateDock();
    }
    hd.onApps(renderApps);
    hd.apps().then(renderApps);
    const linksBox = el.querySelector('.ln-links');
    function renderLinks(list) {
      linksBox.innerHTML = '';
      for (const l of list) {
        const b = h(`<button class="ln-link" title="${esc(l.url)}">${l.icon ? `<img class="ln-fav" src="${esc(l.icon)}" alt="">` : `<i class="ln-face" style="--c:${esc(l.color)}"><b></b><b></b></i>`}<span>${esc(l.name)}</span><em class="ln-lx" title="Remove">${Icon('x')}</em></button>`);
        b.addEventListener('click', (e) => {
          e.stopPropagation();
          if (e.target.closest('.ln-lx')) return hd.linkRemove(l.id);
          hd.linkOpen(l.id);
          opts.onLaunch && opts.onLaunch();
        });
        linksBox.appendChild(b);
      }
      const add = h(`<div class="ln-link-add"><button class="ln-link ln-plus">${Icon('plus')}<span>Add link</span></button><form class="ln-link-form" hidden><input name="url" placeholder="github.com/me" spellcheck="false"><button>Add</button></form></div>`);
      const form = add.querySelector('form'), input = form.querySelector('input');
      add.querySelector('.ln-plus').addEventListener('click', (e) => { e.stopPropagation(); add.querySelector('.ln-plus').hidden = true; form.hidden = false; input.focus(); });
      input.addEventListener('keydown', (e) => { e.stopPropagation(); if (e.key === 'Escape') renderLinks(list); });
      form.addEventListener('submit', (e) => { e.preventDefault(); if (input.value.trim()) hd.linkAdd('', input.value.trim()); else renderLinks(list); });
      linksBox.appendChild(add);
      updateDock();
    }
    hd.onLinks(renderLinks);
    hd.links().then(renderLinks);
    hd.onState(renderCmds);
    hd.getState().then(renderCmds);
    return { el };
  }

  function weather(el, opts = {}) {
    el.classList.add('wx');
    el.classList.toggle('compact', !!opts.compact);
    let expanded = false;
    const settings = () => hd.openMenu('settings:weather');
    function render(w) {
      const ready = w && !w.error && Number.isFinite(w.temp);
      const night = ready ? !w.day : new Date().getHours() < 6 || new Date().getHours() >= 19;
      const kind = ready ? w.icon : 'sun';
      const wet = ['rain','drizzle','storm','snow'].includes(kind);
      const cloudy = ['cloud','fog','cloud-sun'].includes(kind);
      el.dataset.sky = wet ? 'wet' : night ? 'night' : cloudy ? 'cloudy' : 'day';
      const days = ready ? (w.daily || []).slice(0,5) : [];
      const now = days[0]?.date ? parseYmd(days[0].date) : new Date();
      const date = now.toLocaleDateString('en-US',{weekday:'short',month:'short',day:'numeric'});
      const icon = night && kind==='sun' ? 'moon' : kind;
      const scene = `<span class="sky" aria-hidden="true"><i class="orb"></i>
        <svg viewBox="0 0 400 90" preserveAspectRatio="none">
          <path d="M0 73L46 68 92 75 135 65 164 68 209 40 225 48 243 37 257 42 272 35 295 50 320 44 342 49 370 33 400 28V90H0Z"/>
          <path d="M0 82L64 72 99 74 161 66 191 71 242 54 270 63 312 54 345 61 400 38V90H0Z"/>
          <path d="M0 90V81L66 76 101 82 160 76 202 82 264 68 309 73 355 60 400 66V90Z"/>
        </svg></span>`;
      const body = ready ? `<span class="sky-head"><b>${esc(w.place)}</b> · ${date}</span>
        <span class="sky-main"><strong>${esc(w.temp)}${esc(w.unit)}</strong><span>${Icon(icon)}${esc(w.text)}</span></span>
        ${days.length ? `<span class="sky-range">H ${days[0].max}° &nbsp; L ${days[0].min}°</span>` : ''}` :
        `<span class="sky-head">${date}</span><b class="sky-title">${w?.error?'Weather unavailable':'Weather'}</b><span class="sky-cta">${w?.error?'Check weather settings':'Choose your city'} ${Icon('right')}</span>`;
      el.innerHTML = `<button class="sky-face">${scene}${body}</button>`;
      const face = el.querySelector('button');
      if (!ready) {
        if (w?.error) face.title = w.error;
        face.onclick = settings;
        return;
      }
      const details = h(`<div class="sky-details">
        <div class="wx-days">${days.map((d,i)=>`<div><span>${i?parseYmd(d.date).toLocaleDateString('en-US',{weekday:'short'}):'Today'}</span>${Icon(d.icon)}<b>${d.max}°</b><small>${d.min}°</small></div>`).join('')}</div>
        <div class="sky-foot"><span>Feels like ${esc(w.feels)}°</span><span>${esc(w.humidity)}% humidity</span><span>${esc(w.wind)} km/h</span><button title="Weather settings" aria-label="Weather settings">${Icon('settings')}</button></div>
      </div>`);
      el.append(details);
      details.querySelector('button').onclick = settings;
      if (!opts.compact) {
        face.title='Weather settings';
        face.onclick=settings;
      } else {
        const sync = () => {
          details.hidden = !expanded;
          face.setAttribute('aria-expanded', String(expanded));
          face.title=expanded?'Hide forecast':'Show forecast';
        };
        face.onclick = () => { expanded=!expanded; sync(); };
        sync();
      }
    }
    hd.onWeather(render);
    hd.weather().then(render);
    return { el };
  }


  function claudeUsage(el, opts = {}) {
    el.classList.add('cu');
    el.innerHTML = '<div class="cu-loading">Reading Claude Code transcripts…</div>';
    function render(u) {
      if (!u || !u.available) {
        el.innerHTML = `<div class="cu-none">${Icon('claude')}<b>No Claude Code data found</b><span>Usage appears here after you use Claude Code on this computer.</span></div>`;
        return;
      }
      const max = Math.max(1, ...u.week.map((d) => d.total));
      el.innerHTML = `
        <div class="cu-top">
          <div class="cu-big"><span>Tokens today</span><b>${fmtNum(u.today.total)}</b><small>${u.today.messages} responses · ${u.today.sessions} session${u.today.sessions === 1 ? '' : 's'}</small></div>
          <div class="cu-big"><span>Last 5 hours</span><b>${fmtNum(u.window.total)}</b><small>${u.window.messages} responses</small></div>
        </div>
        <div class="cu-split">
          <div><i style="background:#9d7bff"></i>Input <b>${fmtNum(u.today.input)}</b></div>
          <div><i style="background:#34d399"></i>Output <b>${fmtNum(u.today.output)}</b></div>
          <div><i style="background:#fbbf24"></i>Cache write <b>${fmtNum(u.today.cacheWrite)}</b></div>
          <div><i style="background:#38bdf8"></i>Cache read <b>${fmtNum(u.today.cacheRead)}</b></div>
        </div>
        <div class="cu-week">${u.week.map((d, i) => `<div class="cu-bar" title="${d.date}: ${fmtNum(d.total)} tokens"><i style="height:${Math.max(3, (d.total / max) * 100)}%;--i:${i}"></i><span>${parseYmd(d.date).toLocaleDateString('en-US', { weekday: 'narrow' })}</span></div>`).join('')}</div>
        <div class="cu-foot">${u.active.length ? `<span class="cu-live"><i></i>Active: ${u.active.map(esc).join(', ')}</span>` : '<span>No active session</span>'}${u.models[0] ? `<span>Mostly ${esc(u.models[0].model)}</span>` : ''}</div>`;
    }
    hd.onClaude(render);
    return {
      el,
      start() { hd.claudeWatch(true); hd.claudeUsage().then(render); },
      stop() { hd.claudeWatch(false); }
    };
  }

  function ports(el) {
    el.classList.add('pt');
    el.innerHTML = `
      <div class="pt-head"><label class="search">${Icon('search')}<input placeholder="Filter by port or process…" spellcheck="false"></label><button class="ib pt-refresh" title="Refresh">${Icon('refresh')}</button></div>
      <div class="pt-cols"><span>Port</span><span>Process</span><span>Address</span><span>PID</span><span></span></div>
      <div class="pt-list"><div class="pt-empty">Loading…</div></div>`;
    const list = el.querySelector('.pt-list');
    const input = el.querySelector('input');
    let data = [];
    const confirmFor = new Set();
    input.addEventListener('input', render);
    input.addEventListener('keydown', (e) => e.stopPropagation());
    el.querySelector('.pt-refresh').addEventListener('click', (e) => { e.stopPropagation(); load(); });
    async function load() {
      el.querySelector('.pt-refresh').classList.add('spin');
      data = await hd.ports();
      el.querySelector('.pt-refresh').classList.remove('spin');
      render();
    }
    function render() {
      const term = input.value.trim().toLowerCase();
      const rows = data.filter((p) => !term || String(p.port).includes(term) || p.name.toLowerCase().includes(term));
      list.innerHTML = rows.length ? '' : '<div class="pt-empty">No listening ports match.</div>';
      rows.forEach((p, i) => {
        const key = p.port + ':' + p.pid;
        const row = h(`<div class="pt-row ${confirmFor.has(key) ? 'confirm' : ''}" style="--i:${Math.min(i, 15)}">
          <b class="pt-port">${p.port}</b><span class="pt-name">${esc(p.name)}</span><span class="pt-addr">${p.local ? 'localhost' : esc(p.addrs[0])}</span><span class="pt-pid">${p.pid}</span>
          <button class="pt-kill" ${p.protected ? 'disabled' : ''}><span class="a">Stop</span><span class="b">Sure?</span></button></div>`);
        row.querySelector('.pt-kill').addEventListener('click', async (e) => {
          e.stopPropagation();
          if (!confirmFor.has(key)) { confirmFor.add(key); row.classList.add('confirm'); setTimeout(() => { confirmFor.delete(key); row.classList.remove('confirm'); }, 2600); return; }
          confirmFor.delete(key);
          row.classList.add('gone');
          await hd.killProc([p.pid], `${p.name} (:${p.port})`);
          setTimeout(load, 400);
        });
        list.appendChild(row);
      });
    }
    return { el, start: load, stop() {} };
  }

  function calc(q) {
    const src = q.replace(/×/g, '*').replace(/÷/g, '/').replace(/,/g, '.').replace(/\s+/g, '');
    if (!/^[\d.+\-*/%^()]+$/.test(src) || !/\d/.test(src) || !/[+\-*/%^]/.test(src.replace(/^-/, ''))) return null;
    let i = 0;
    const peek = () => src[i];
    function num() {
      const m = src.slice(i).match(/^\d*\.?\d+/);
      if (!m) throw 0;
      i += m[0].length;
      return parseFloat(m[0]);
    }
    function unary() {
      if (peek() === '-') { i++; return -unary(); }
      if (peek() === '+') { i++; return unary(); }
      if (peek() === '(') { i++; const v = expr(); if (src[i++] !== ')') throw 0; return v; }
      return num();
    }
    function power() {
      const b = unary();
      if (peek() === '^') { i++; return b ** power(); }
      return b;
    }
    function term() {
      let v = power();
      while ('*/%'.includes(peek()) && peek()) {
        const op = src[i++], r = power();
        v = op === '*' ? v * r : op === '/' ? v / r : v % r;
      }
      return v;
    }
    function expr() {
      let v = term();
      while ((peek() === '+' || peek() === '-')) { const op = src[i++]; const r = term(); v = op === '+' ? v + r : v - r; }
      return v;
    }
    try {
      const v = expr();
      if (i !== src.length || !isFinite(v)) return null;
      return Number.isInteger(v) ? String(v) : String(+v.toFixed(10));
    } catch {
      return null;
    }
  }
  const UNITS = {
    km: ['len', 1000], m: ['len', 1], cm: ['len', 0.01], mm: ['len', 0.001], mi: ['len', 1609.344], mile: ['len', 1609.344], miles: ['len', 1609.344], ft: ['len', 0.3048], feet: ['len', 0.3048], in: ['len', 0.0254], inch: ['len', 0.0254], yd: ['len', 0.9144],
    kg: ['mass', 1], g: ['mass', 0.001], lb: ['mass', 0.45359237], lbs: ['mass', 0.45359237], oz: ['mass', 0.028349523],
    l: ['vol', 1], ml: ['vol', 0.001], gal: ['vol', 3.785411784], floz: ['vol', 0.0295735],
    kb: ['data', 1024], mb: ['data', 1024 ** 2], gb: ['data', 1024 ** 3], tb: ['data', 1024 ** 4], b: ['data', 1],
    kmh: ['spd', 1], mph: ['spd', 1.609344], ms: ['spd', 3.6]
  };
  function convert(q) {
    const m = q.trim().toLowerCase().match(/^(-?[\d.,]+)\s*([a-z°]+)\s+(?:to|in|=)\s+([a-z°]+)$/);
    if (!m) return null;
    const v = parseFloat(m[1].replace(',', '.'));
    let [from, to] = [m[2].replace('°', ''), m[3].replace('°', '')];
    const temp = { c: 1, f: 1, k: 1 };
    if (temp[from] && temp[to]) {
      const c = from === 'c' ? v : from === 'f' ? (v - 32) * 5 / 9 : v - 273.15;
      const out = to === 'c' ? c : to === 'f' ? c * 9 / 5 + 32 : c + 273.15;
      return `${+out.toFixed(2)} °${to.toUpperCase()}`;
    }
    const a = UNITS[from], b = UNITS[to];
    if (!a || !b || a[0] !== b[0]) return null;
    return `${+((v * a[1]) / b[1]).toFixed(4)} ${to}`;
  }
  function score(text, q) {
    text = text.toLowerCase();
    if (text.startsWith(q)) return 100 - text.length * 0.1;
    const i = text.indexOf(q);
    if (i >= 0) return 70 - i;
    let ti = 0, s = 0;
    for (const ch of q) {
      const j = text.indexOf(ch, ti);
      if (j < 0) return -1;
      s += j === ti ? 3 : 1;
      ti = j + 1;
    }
    return 20 + s;
  }

  function palette(el, opts) {
    el.classList.add('pl');
    el.innerHTML = `
      <div class="pl-input"><span>${Icon('search')}</span><input placeholder="Type a command, app, task or a sum…" spellcheck="false"><kbd>Esc</kbd></div>
      <div class="pl-list"></div>
      <div class="pl-foot"><span><kbd>↑</kbd><kbd>↓</kbd> navigate</span><span><kbd>Enter</kbd> run</span><span>Try “25*4”, “10 km to mi”, “!high Call mom tomorrow”</span></div>`;
    const input = el.querySelector('input');
    const list = el.querySelector('.pl-list');
    let results = [], sel = 0;
    let sources = { apps: [], tasks: [], clips: [] };
    hd.apps().then((d) => (sources.apps = d.apps));
    hd.onApps((d) => (sources.apps = d.apps));
    hd.tasks().then((d) => (sources.tasks = d.tasks));
    hd.onTasks((d) => (sources.tasks = d.tasks));
    hd.onClips((d) => (sources.clips = d.items));

    function items(q) {
      const out = [];
      const state = opts.state();
      const add = (group, icon, title, sub, run, extra = 0, image = null, alt = '') => out.push({ group, icon, title, sub, run, extra, image, alt });
      const raw = q.trim();
      const ql = raw.toLowerCase();
      const c = raw && calc(raw);
      if (c) add('Calculator', 'calc', c, `${raw} =  · Enter copies the result`, () => navigator.clipboard.writeText(c), 1000);
      const cv = raw && convert(raw);
      if (cv) add('Convert', 'move', cv, raw + ' · Enter copies the result', () => navigator.clipboard.writeText(cv), 1000);

      for (const a of opts.actions()) add('Actions', a.icon, t(a.title), t(a.sub || ''), a.run, 0, null, a.title);
      for (const cm of state.commands) add('Commands', cm.icon, cm.name, cm.cmd, () => hd.run(cm.id));
      for (const a of sources.apps) add('Apps', a.glyph || 'app', a.name, 'Open app', () => hd.appLaunch(a.id), 0, a.icon);
      for (const t of sources.tasks.filter((x) => x.status !== 'done')) add('Tasks', 'flag', t.title, t.due ? 'Due ' + dueLabel(t.due) : 'Open task', () => opts.openTab('tasks'));
      for (const cl of sources.clips.slice(0, 30)) if (cl.text) add('Clipboard', cl.type === 'link' ? 'link' : 'text', cl.text.slice(0, 90), 'Copy again', () => hd.clipCopy(cl.id));

      let scored;
      if (!ql) scored = out.filter((x) => ['Actions', 'Commands'].includes(x.group)).map((x) => ({ ...x, s: 0 }));
      else scored = out.map((x) => ({ ...x, s: x.extra >= 1000 ? 1000 : Math.max(score(x.title, ql), x.alt ? score(x.alt, ql) : -1, score(x.sub || '', ql) - 30) })).filter((x) => x.s >= 0).sort((a, b) => b.s - a.s);
      scored = scored.slice(0, 40);
      if (raw) {
        const quick = parseQuick(raw);
        scored.push({ group: 'Create', icon: 'plus', title: `Add task “${quick.title || raw}”`, sub: [quick.priority ? PRIO[quick.priority].label + ' priority' : '', quick.due ? 'due ' + dueLabel(quick.due) : ''].filter(Boolean).join(' · ') || 'New task', run: () => hd.taskSave({ title: quick.title || raw, priority: quick.priority, due: quick.due }) });
        scored.push({ group: 'Create', icon: 'terminal', title: `Run “${raw}”`, sub: 'In a new terminal', run: () => hd.runRaw(raw) });
        scored.push({ group: 'Create', icon: 'globe', title: `Search the web for “${raw}”`, sub: 'Opens your browser', run: () => hd.openUrl('https://www.google.com/search?q=' + encodeURIComponent(raw)) });
      }
      return scored;
    }
    function render() {
      results = items(input.value);
      sel = Math.min(sel, Math.max(0, results.length - 1));
      list.innerHTML = '';
      let group = '';
      results.forEach((r, i) => {
        if (r.group !== group) { group = r.group; list.appendChild(h(`<div class="pl-group">${esc(group)}</div>`)); }
        const row = h(`<button class="pl-item ${i === sel ? 'sel' : ''}" data-i="${i}"><span class="pl-ic">${r.image ? `<img src="${esc(r.image)}" alt="">` : Icon(r.icon)}</span><span class="pl-t"><b${['Actions', 'Create'].includes(r.group) ? '' : ' data-raw'}>${esc(r.title)}</b><small${r.group === 'Commands' ? ' data-raw' : ''}>${esc(r.sub || '')}</small></span><kbd>↵</kbd></button>`);
        row.addEventListener('mousemove', () => { if (sel !== i) { sel = i; mark(); } });
        row.addEventListener('click', (e) => { e.stopPropagation(); exec(i); });
        list.appendChild(row);
      });
      if (!results.length) list.appendChild(h('<div class="pl-none">No results</div>'));
    }
    function mark() {
      list.querySelectorAll('.pl-item').forEach((x) => x.classList.toggle('sel', Number(x.dataset.i) === sel));
      list.querySelector('.pl-item.sel')?.scrollIntoView({ block: 'nearest' });
    }
    function exec(i) {
      const r = results[i];
      if (!r) return;
      r.run();
      opts.onDone && opts.onDone(r);
    }
    input.addEventListener('input', () => { sel = 0; render(); });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown') { e.preventDefault(); sel = Math.min(results.length - 1, sel + 1); mark(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); sel = Math.max(0, sel - 1); mark(); }
      else if (e.key === 'Enter') { e.preventDefault(); exec(sel); }
      else if (e.key === 'Escape') { e.preventDefault(); opts.onClose && opts.onClose(); }
      e.stopPropagation();
    });
    return {
      el,
      open() { input.value = ''; sel = 0; render(); setTimeout(() => input.focus(), 30); },
      refresh: render
    };
  }


  function wallpapers(el, opts = {}) {
    el.classList.add('wp');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = opts.compact ? `
      <div class="wp-head">
        <div class="wp-chips"><button data-v="recent">Recent</button><button data-v="builtin" class="on">Built-in</button><button data-v="mine">My folder</button></div>
        <span class="wp-count"></span>
        <button class="wp-round wp-shuffle" title="Surprise me">${Icon('refresh')}</button>
        <button class="wp-round wp-add" title="Add pictures">${Icon('folder')}</button>
      </div>
      <div class="wp-row wp-flow"></div>` : `
      <div class="wp-head">
        <div class="wp-seg"><button data-v="builtin" class="on">Built-in</button><button data-v="mine">My pictures</button><button data-v="recent">Recent</button></div>
        <span class="wp-count"></span>
        <button class="wp-btn wp-shuffle" title="Surprise me">${Icon('refresh')}</button>
        <button class="wp-btn wp-add">${Icon('plus')}Add</button>
      </div>
      <div class="wp-row"></div>`;
    const row = el.querySelector('.wp-row');
    let data = null, view = 'builtin', busy = null, focus = 0;
    el.querySelectorAll('.wp-seg button, .wp-chips button').forEach((b) => b.addEventListener('click', (e) => {
      e.stopPropagation();
      selectView(b.dataset.v);
    }));
    el.querySelector('.wp-add').addEventListener('click', async (e) => {
      e.stopPropagation();
      const r = await hd.wallPick();
      if (r && r.added) selectView('mine');
    });
    el.querySelector('.wp-shuffle').addEventListener('click', (e) => { e.stopPropagation(); hd.wallStep(0); });
    let wheelAt = 0;
    row.addEventListener('wheel', (e) => {
      if (opts.compact) {
        e.preventDefault(); e.stopPropagation();
        if (performance.now() - wheelAt < 140) return;
        wheelAt = performance.now();
        const d = (Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX) > 0 ? 1 : -1;
        setFocus(focus + d);
        return;
      }
      if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) { row.scrollBy({ left: e.deltaY * 1.4, behavior: 'smooth' }); e.preventDefault(); e.stopPropagation(); }
    }, { passive: false });
    el.addEventListener('dragover', (e) => { if (e.dataTransfer.types.includes('Files')) { e.preventDefault(); el.classList.add('over'); } });
    el.addEventListener('dragleave', (e) => { if (!el.contains(e.relatedTarget)) el.classList.remove('over'); });
    el.addEventListener('drop', async (e) => {
      el.classList.remove('over');
      const p = Array.from(e.dataTransfer.files || []).map(hd.pathOf).filter(Boolean);
      if (!p.length) return;
      e.preventDefault();
      const r = await hd.wallAdd(p);
      if (r && r.added) selectView('mine');
    });
    function selectView(v) {
      view = v;
      el.querySelectorAll('.wp-seg button, .wp-chips button').forEach((x) => x.classList.toggle('on', x.dataset.v === v));
      render(true);
    }
    function setFocus(i) {
      const cards = [...row.querySelectorAll('.wp-card')];
      if (!cards.length) return;
      focus = Math.max(0, Math.min(cards.length - 1, i));
      cards.forEach((c, k) => {
        const o = k - focus, a = Math.abs(o), s = Math.sign(o);
        c.style.setProperty('--o', o);
        c.style.transform = o === 0 ? 'translateX(-50%)' : `translateX(calc(-50% + ${s * (150 + (a - 1) * 66)}px)) perspective(700px) rotateY(${-s * 52}deg) scale(${1 - a * 0.04})`;
        c.style.zIndex = 20 - a;
        c.style.opacity = a > 3 ? 0 : 1;
        c.style.pointerEvents = a > 3 ? 'none' : '';
        c.classList.toggle('focus', o === 0);
      });
    }

    function render(reset) {
      if (!data) { row.innerHTML = `<div class="wp-empty"><span class="spin"></span>Painting wallpapers…</div>`; return; }
      const items = data[view] || [];
      el.querySelector('.wp-count').textContent = `${items.length} ${items.length === 1 ? 'picture' : 'pictures'}`;
      row.innerHTML = '';
      if (!items.length) {
        row.appendChild(h(`<div class="wp-empty">${view === 'mine' ? `${Icon('image')}<b>Your pictures go here</b><span>Click Add, or drop pictures right here.</span>` : `${Icon('image')}<b>Nothing yet</b><span>Wallpapers you use show up here.</span>`}</div>`));
        return;
      }
      items.forEach((it, i) => {
        const card = h(`<button class="wp-card ${it.id === data.current ? 'on' : ''} ${busy === it.id ? 'busy' : ''}" style="--i:${Math.min(i, 10)}" title="${esc(it.name)}">
          <img src="${it.thumb || ''}" alt=""><span class="wp-name">${esc(it.name)}</span>
          ${it.id === data.current ? `<span class="wp-on">${Icon('check')}On desktop</span>` : ''}
          ${it.mine ? `<span class="wp-x" title="Remove">${Icon('x')}</span>` : ''}<span class="wp-spin"><span class="spin"></span></span></button>`);
        card.addEventListener('click', async (e) => {
          e.stopPropagation();
          if (e.target.closest('.wp-x')) { card.classList.add('gone'); setTimeout(() => hd.wallRemove(it.id), 200); return; }
          if (opts.compact && i !== focus) return setFocus(i);
          if (busy) return;
          busy = it.id;
          card.classList.add('busy');
          await hd.wallApply(it.id);
          busy = null;
          render();
        });
        row.appendChild(card);
      });
      if (opts.compact) {
        const cur = items.findIndex((x) => x.id === data.current);
        setFocus(reset ? (cur >= 0 ? cur : Math.min(2, items.length - 1)) : focus);
      } else if (reset) row.scrollLeft = 0;
    }
    hd.onWalls((d) => { data = d; render(); });
    let loaded = false;
    new IntersectionObserver(([e]) => {
      if (e.isIntersecting && !loaded) { loaded = true; render(); hd.walls().then((d) => { data = d; render(true); }); }
    }).observe(el);
    return { el };
  }

  window.Modules = { tasks, focus, shelf, clipboard, launcher, weather, claudeUsage, ports, palette, wallpapers, parseQuick, dueLabel, PRIO };
})();

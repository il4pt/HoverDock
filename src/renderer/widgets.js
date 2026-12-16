(function () {
  const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
  const fmtTime = (ms) => {
    if (!isFinite(ms) || ms < 0) ms = 0;
    const s = Math.floor(ms / 1000);
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  };
  const fmtBytes = (b) => {
    if (b == null) return '--';
    const gb = b / 1024 ** 3;
    if (gb >= 1) return gb.toFixed(1) + ' GB';
    return Math.round(b / 1024 ** 2) + ' MB';
  };
  const fmtMbps = (bps) => {
    const v = (bps * 8) / 1e6;
    return v >= 100 ? v.toFixed(0) + ' Mbps' : v.toFixed(1) + ' Mbps';
  };

  const mediaState = { media: { has: false }, art: null, listeners: new Set() };
  function emitMedia() { mediaState.listeners.forEach((f) => f(mediaState)); }
  window.hd.onMedia((m) => { mediaState.media = m; emitMedia(); });
  window.hd.onMediaArt((a) => { mediaState.art = a; emitMedia(); });
  window.hd.getMedia().then((r) => {
    if (!r) return;
    if (r.media) mediaState.media = r.media;
    if (r.art) mediaState.art = r.art;
    emitMedia();
  });
  function mediaPos(m) {
    if (!m || !m.has) return 0;
    const base = m.updated > 0 ? m.updated : m.received;
    let p = m.pos + (m.playing ? Date.now() - base : 0);
    if (m.dur > 0) p = Math.min(p, m.dur);
    return Math.max(0, p);
  }

  const tintCache = new Map();
  function tintOf(src) {
    return new Promise((resolve) => {
      if (!src) return resolve(null);
      if (tintCache.has(src)) return resolve(tintCache.get(src));
      const img = new Image();
      img.onload = () => {
        const c = document.createElement('canvas');
        c.width = c.height = 24;
        const x = c.getContext('2d');
        x.drawImage(img, 0, 0, 24, 24);
        const d = x.getImageData(0, 0, 24, 24).data;
        let best = null, bestScore = -1, r = 0, g = 0, b = 0, n = 0;
        for (let i = 0; i < d.length; i += 4) {
          const R = d[i], G = d[i + 1], B = d[i + 2];
          const max = Math.max(R, G, B), min = Math.min(R, G, B);
          const sat = max ? (max - min) / max : 0;
          const score = sat * (max / 255) * (max > 40 ? 1 : 0.2);
          if (score > bestScore) { bestScore = score; best = [R, G, B]; }
          r += R; g += G; b += B; n++;
        }
        const col = bestScore > 0.25 ? best : [r / n, g / n, b / n];
        const out = `rgb(${col.map((v) => Math.round(v)).join(',')})`;
        if (tintCache.size >= 3) tintCache.delete(tintCache.keys().next().value);
        tintCache.set(src, out);
        resolve(out);
      };
      img.onerror = () => resolve(null);
      img.src = src;
    });
  }

  function media(el, opts = {}) {
    el.classList.add('mp');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = `
      
      <div class="mp-live">
        <div class="mp-top">
          <div class="mp-art"><img alt=""><div class="mp-noart">${Icon('music')}</div><span class="mp-badge">${Icon('spotify')}</span></div>
          <div class="mp-meta">
            <div class="mp-source"><span>${Icon('spotify')}</span><b></b></div>
            <div class="mp-title"></div>
            <div class="mp-artist"></div>
            <div class="mp-album"></div>
          </div>
          <div class="mp-eq"><i></i><i></i><i></i><i></i></div>
        </div>
        <div class="mp-bar">
          <span class="mp-t1">0:00</span>
          <input class="mp-track" type="range" min="0" max="1000" step="1" value="0" aria-label="Seek">
          <span class="mp-t2">-0:00</span>
        </div>
        <div class="mp-ctrl">
          <button class="mp-btn" data-c="prev" title="Previous">${Icon('prev')}</button>
          <button class="mp-btn big" data-c="toggle" title="Play / Pause"><span class="pl">${Icon('play')}</span><span class="pa">${Icon('pause')}</span></button>
          <button class="mp-btn" data-c="next" title="Next">${Icon('next')}</button>
        </div>
      </div>
      <div class="mp-empty">
        <div class="mp-empty-ic">${Icon('spotify')}</div>
        <div><b>Ready to listen?</b><span>Play music in Spotify or another media app.</span></div>
        <button class="mp-open">Open Spotify</button>
      </div>`;
    const q = (s) => el.querySelector(s);
    const img = q('.mp-art img');
    const volume = el.id === 'player' ? document.querySelector('.music-wrap .vol-row') :
      el.id === 'bigPlayer' ? document.querySelector('.music-page .vol-big') : null;
    if (volume) {
      volume.className = 'mp-volume';
      volume.querySelector('input').setAttribute('aria-label','System volume');
      volume.querySelector('button').title='Mute or unmute system audio';
      el.append(volume);
    }
    const seek = q('.mp-track');
    let seeking = false;
    const paintSeek = pct => {
      seek.value = Math.round(pct * 10);
      seek.style.setProperty('--played',pct+'%');
    };
    let local = null;

    el.querySelectorAll('.mp-btn').forEach((b) =>
      b.addEventListener('click', (e) => {
        e.stopPropagation();
        const c = b.dataset.c;
        b.classList.remove('tap'); void b.offsetWidth; b.classList.add('tap');
        if (c === 'toggle' && local) {
          mediaState.media = { ...local, pos: mediaPos(local), updated: Date.now(), playing: !local.playing };
          emitMedia();
        }
        window.hd.mediaCmd(c);
      })
    );
    seek.addEventListener('input', () => {
      if (!local?.dur) return;
      seeking = true;
      const fraction = Number(seek.value)/1000;
      paintSeek(fraction*100);
      q('.mp-t1').textContent = fmtTime(fraction*local.dur);
      q('.mp-t2').textContent = '-' + fmtTime((1-fraction)*local.dur);
    });
    seek.addEventListener('change', () => {
      seeking = false;
      if (!local?.dur) return;
      const ms = Math.round(Number(seek.value)*local.dur/1000);
      mediaState.media = { ...local, pos: ms, updated: Date.now() };
      emitMedia();
      window.hd.mediaCmd('seek',ms);
    });
    seek.onpointercancel = seek.onblur = () => { seeking=false; tickPos(); };
    seek.onkeydown = e => e.stopPropagation();
    q('.mp-open').addEventListener('click', (e) => {
      e.stopPropagation();
      window.hd.openApp('spotify');
    });

    let lastKey = null, posTimer = null, visible = false;
    function schedule() {
      const spinning = visible && !document.hidden && local?.has && local.playing;
      el.classList.toggle('spinning', !!spinning);
      const run = spinning && local.dur>0;
      if (!run) { clearInterval(posTimer); posTimer=null; }
      else if (!posTimer) posTimer=setInterval(tickPos,500);
    }
    function render(s) {
      const m = s.media;
      local = m;
      el.classList.toggle('empty', !m.has || !m.title);
      schedule();
      if (!m.has || !m.title) {
        img.removeAttribute('src');
        el.classList.remove('has-art','playing','spotify');
        el.style.removeProperty('--tint');
        lastKey=null;
        return;
      }
      q('.mp-source b').textContent = /spotify/i.test(m.app||'') ? 'Spotify' : /youtube/i.test(m.app||'') ? 'YouTube' : 'Now playing';
      q('[data-c="toggle"]').title = m.playing ? 'Pause' : 'Play';
      seek.disabled = !(m.dur>0);
      el.classList.toggle('playing', !!m.playing);
      el.classList.toggle('spotify', /spotify/i.test(m.app || ''));
      const key=m.key || [m.title,m.artist,m.album].join('|');
      if (key !== lastKey) {
        lastKey = key;
        seeking=false;
        q('.mp-title').title=m.title;
        q('.mp-title').textContent = m.title || 'Unknown';
        q('.mp-artist').textContent = m.artist || '';
        q('.mp-album').textContent = m.album || '';
        el.classList.remove('swap'); void el.offsetWidth; el.classList.add('swap');
      }
      const art = s.art && s.art.key === m.key ? s.art.art : null;
      if (art && img.getAttribute('src') !== art) {
        img.src = art;
        tintOf(art).then(t => {if (t && img.getAttribute('src')===art) el.style.setProperty('--tint',t);});
      } else if (!art && img.hasAttribute('src')) {
        img.removeAttribute('src');
        el.style.removeProperty('--tint');
      }
      el.classList.toggle('has-art', !!art);
      tickPos();
    }
    function tickPos() {
      if (!local?.has || seeking) return;
      const p = Math.max(0,mediaPos(local)||0);
      paintSeek(local.dur ? Math.min(100,p/local.dur*100) : 0);
      seek.setAttribute('aria-valuetext',fmtTime(p)+' / '+fmtTime(local.dur||0));
      q('.mp-t1').textContent = fmtTime(p);
      q('.mp-t2').textContent = '-' + fmtTime((local.dur || 0) - p);
    }
    mediaState.listeners.add(render);
    render(mediaState);
    document.addEventListener('visibilitychange',schedule);
    new IntersectionObserver(([e]) => {
      visible = e.isIntersecting;
      schedule();
      if (visible) tickPos();
    }).observe(el);
    return { el };
  }

  const TILES = [
    { k: 'cpu', label: 'CPU', icon: 'cpu' },
    { k: 'up', label: 'NET UP', icon: 'up' },
    { k: 'ram', label: 'RAM', icon: 'ram' },
    { k: 'down', label: 'NET DOWN', icon: 'down' },
    { k: 'gpu', label: 'GPU', icon: 'gpu' },
    { k: 'disk', label: 'DISK', icon: 'disk' }
  ];
  let hwUid = 0;
  function smoothPath(pts) {
    let d = `M${pts[0][0]},${pts[0][1]}`;
    for (let i = 1; i < pts.length; i++) {
      const [x0, y0] = pts[i - 1], [x1, y1] = pts[i];
      const mx = +((x0 + x1) / 2).toFixed(1);
      d += `C${mx},${y0} ${mx},${y1} ${x1},${y1}`;
    }
    return d;
  }
  function monitor(el, opts = {}) {
    const big = !!opts.big;
    const N = big ? 60 : 30;
    const W = 300, H = 60;
    el.classList.add('hw');
    if (big) el.classList.add('big');
    el.innerHTML = TILES.map((t, i) => {
      const gid = 'hwg' + ++hwUid;
      const chart = big && t.k !== 'disk'
        ? `<svg class="hw-chart" viewBox="0 0 ${W} ${H}" preserveAspectRatio="none">
             <defs><linearGradient id="${gid}" x1="0" y1="0" x2="0" y2="1">
               <stop offset="0" style="stop-color:var(--c);stop-opacity:.45"/><stop offset="1" style="stop-color:var(--c);stop-opacity:0"/>
             </linearGradient></defs>
             <path class="area" fill="url(#${gid})"/><path class="ln"/>
           </svg>`
        : '';
      return `
      <div class="hw-tile" data-k="${t.k}" style="--i:${i}">
        <div class="hw-head">
          <div class="hw-ic">${Icon(t.icon)}</div>
          <div class="hw-txt">
            <div class="hw-label">${t.label}</div>
            <div class="hw-val">--</div>
            ${big ? '<div class="hw-sub"></div>' : ''}
          </div>
        </div>
        ${chart}
        ${!big || t.k === 'disk' ? '<div class="hw-meter"><div></div></div>' : ''}
        ${big && t.k === 'disk' ? '<div class="hw-legend"><span><i></i>Used</span><span><i class="free"></i>Free</span></div>' : ''}
      </div>`;
    }).join('');
    const hist = Object.fromEntries(TILES.map((t) => [t.k, []]));
    const maxNet = { up: 1, down: 1 };

    function chart(k, values, max) {
      const svg = el.querySelector(`[data-k="${k}"] .hw-chart`);
      if (!svg || values.length < 2) return;
      const pts = values.map((v, i) => [+((i / (N - 1)) * W).toFixed(1), +(H - 3 - (Math.min(v, max) / max) * (H - 8)).toFixed(1)]);
      const d = smoothPath(pts);
      svg.querySelector('.ln').setAttribute('d', d);
      svg.querySelector('.area').setAttribute('d', d + `L${W},${H}L0,${H}Z`);
    }
    function set(k, val, pct, sub) {
      const tile = el.querySelector(`[data-k="${k}"]`);
      tile.querySelector('.hw-val').textContent = val;
      const m = tile.querySelector('.hw-meter > div');
      if (m) m.style.width = (pct == null ? 0 : Math.max(2, Math.min(100, pct))) + '%';
      tile.classList.toggle('hot', pct != null && pct > 85 && !['up', 'down'].includes(k));
      tile.classList.toggle('na', pct == null && !['up', 'down'].includes(k));
      if (sub != null && tile.querySelector('.hw-sub')) tile.querySelector('.hw-sub').textContent = sub;
    }
    function push(k, v) {
      const h = hist[k];
      v = v ?? 0;
      if (!h.length) for (let i = 0; i < N - 1; i++) h.push(['up', 'down'].includes(k) ? 0 : v);
      h.push(v);
      if (h.length > N) h.shift();
    }

    const page = el.closest('.page, .view');
    window.hd.onStats((s) => {
      if (document.hidden || (page && !page.classList.contains('active'))) return;
      const ramPct = (s.ramUsed / s.ramTotal) * 100;
      push('cpu', s.cpu); push('ram', ramPct); push('gpu', s.gpu); push('disk', s.disk?.pct);
      push('up', s.up); push('down', s.down);
      maxNet.up = Math.max(...hist.up, 125000); maxNet.down = Math.max(...hist.down, 125000);

      set('cpu', Math.round(s.cpu) + '%', s.cpu, `${s.cores} threads · ${s.cpuName.replace(/\s+/g, ' ')}`);
      set('ram', `${(s.ramUsed / 1024 ** 3).toFixed(1)} / ${(s.ramTotal / 1024 ** 3).toFixed(1)} GB`, ramPct, `${Math.round(ramPct)}% in use`);
      set('gpu', s.gpu == null ? '--' : Math.round(s.gpu) + '%', s.gpu, '3D engine utilisation');
      set('disk', s.disk ? Math.round(s.disk.pct) + '%' : '--', s.disk?.pct, s.disk ? `${fmtBytes(s.disk.used)} used · ${fmtBytes(s.disk.total - s.disk.used)} free` : '');
      set('up', fmtMbps(s.up), (s.up / maxNet.up) * 100, `Peak ${fmtMbps(maxNet.up)}`);
      set('down', fmtMbps(s.down), (s.down / maxNet.down) * 100, `Peak ${fmtMbps(maxNet.down)}`);

      if (big) {
        const auto = (h) => Math.min(100, Math.max(25, Math.max(...h) * 1.3));
        chart('cpu', hist.cpu, auto(hist.cpu)); chart('ram', hist.ram, 100); chart('gpu', hist.gpu, auto(hist.gpu));
        chart('up', hist.up, maxNet.up * 1.15); chart('down', hist.down, maxNet.down * 1.15);
      }
    });
    return { el };
  }

  function tasks(el, opts = {}) {
    el.classList.add('tm');
    if (opts.compact) el.classList.add('compact');
    el.innerHTML = `
      <div class="tm-head">
        <label class="tm-search">${Icon('search')}<input placeholder="Search processes…" spellcheck="false"></label>
        <div class="tm-seg" data-g="filter">
          <button data-v="apps" class="on">Apps</button><button data-v="all">All</button>
        </div>
        <div class="tm-seg" data-g="sort">
          <button data-v="cpu" class="on">CPU</button><button data-v="mem">RAM</button><button data-v="name">Name</button>
        </div>
      </div>
      <div class="tm-cols"><span>Process</span><span>CPU</span><span>Memory</span><span></span></div>
      <div class="tm-list"><div class="tm-loading">Loading processes…</div></div>
      <div class="tm-foot"><span class="tm-count"></span></div>`;
    const list = el.querySelector('.tm-list');
    const input = el.querySelector('input');
    let data = [];
    let filter = 'apps', sort = 'cpu';
    const confirmFor = new Map();

    el.querySelectorAll('.tm-seg').forEach((seg) =>
      seg.addEventListener('click', (e) => {
        const b = e.target.closest('button');
        if (!b) return;
        e.stopPropagation();
        seg.querySelectorAll('button').forEach((x) => x.classList.toggle('on', x === b));
        if (seg.dataset.g === 'filter') filter = b.dataset.v;
        else sort = b.dataset.v;
        render();
      })
    );
    input.addEventListener('input', render);
    input.addEventListener('click', (e) => e.stopPropagation());

    function render() {
      const term = input.value.trim().toLowerCase();
      let rows = data.filter((g) => (filter === 'all' || g.app) && (!term || g.name.toLowerCase().includes(term) || g.title.toLowerCase().includes(term)));
      rows.sort((a, b) => (sort === 'name' ? a.name.localeCompare(b.name) : sort === 'mem' ? b.mem - a.mem : b.cpu - a.cpu || b.mem - a.mem));
      if (opts.limit) rows = rows.slice(0, opts.limit);
      const keep = new Set();
      rows.forEach((g, i) => {
        const key = g.name.toLowerCase();
        keep.add(key);
        let row = list.querySelector(`.tm-row[data-key="${CSS.escape(key)}"]`);
        if (!row) {
          row = document.createElement('div');
          row.className = 'tm-row enter';
          row.dataset.key = key;
          row.innerHTML = `
            <div class="tm-name"><span class="tm-ic"></span><div><b></b><small></small></div><em class="tm-n"></em></div>
            <div class="tm-cpu"><span></span><i><u></u></i></div>
            <div class="tm-mem"></div>
            <button class="tm-kill"><span class="a">End task</span><span class="b">Sure?</span></button>`;
          row.querySelector('.tm-kill').addEventListener('click', (e) => {
            e.stopPropagation();
            const g = row._g;
            if (!g || g.protected) return;
            if (!confirmFor.has(key)) {
              row.classList.add('confirm');
              confirmFor.set(key, setTimeout(() => { row.classList.remove('confirm'); confirmFor.delete(key); }, 2600));
              return;
            }
            clearTimeout(confirmFor.get(key));
            confirmFor.delete(key);
            row.classList.remove('confirm');
            row.classList.add('killing');
            window.hd.killProc(g.pids, g.name).then((r) => {
              if (r && r.ok) {
                row.classList.add('gone');
                data = data.filter((x) => x.name.toLowerCase() !== key);
                setTimeout(() => { row.remove(); render(); }, 380);
              } else row.classList.remove('killing');
            });
          });
          setTimeout(() => row.classList.remove('enter'), 400);
        }
        row._g = g;
        row.style.order = i;
        row.classList.toggle('prot', g.protected);
        row.querySelector('.tm-ic').innerHTML = Icon(g.app ? 'app' : 'gear');
        row.querySelector('b').textContent = g.name;
        row.querySelector('small').textContent = g.title || (g.protected ? 'System process' : 'Background process');
        row.querySelector('.tm-n').textContent = g.pids.length > 1 ? '×' + g.pids.length : '';
        row.querySelector('.tm-cpu span').textContent = g.cpu.toFixed(1) + '%';
        row.querySelector('.tm-cpu u').style.width = Math.min(100, g.cpu * 2) + '%';
        row.querySelector('.tm-mem').textContent = fmtBytes(g.mem);
        row.querySelector('.tm-kill').disabled = g.protected;
        row.querySelector('.tm-kill').title = g.protected ? 'System process, cannot be ended' : 'End every ' + g.name + ' process';
        if (row.parentNode !== list) list.appendChild(row);
      });
      list.querySelectorAll('.tm-row').forEach((r) => !keep.has(r.dataset.key) && !r.classList.contains('gone') && r.remove());
      list.querySelector('.tm-loading')?.remove();
      if (!rows.length && data.length) {
        if (!list.querySelector('.tm-empty')) list.insertAdjacentHTML('beforeend', '<div class="tm-empty">No matching processes</div>');
      } else list.querySelector('.tm-empty')?.remove();
      const total = data.reduce((a, g) => a + g.pids.length, 0);
      el.querySelector('.tm-count').textContent = data.length ? `${total} processes · ${data.filter((g) => g.app).length} apps` : '';
    }

    window.hd.onProcs((p) => {
      data = p.list;
      render();
    });

    let active = false;
    return {
      el,
      start() { if (!active) { active = true; window.hd.watchProcs(true); } },
      stop() { if (active) { active = false; window.hd.watchProcs(false); } }
    };
  }

  window.Widgets = { media, monitor, processes: tasks, tasks, mediaState, fmtTime };
})();

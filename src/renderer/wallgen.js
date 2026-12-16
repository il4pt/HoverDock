(function () {
  function rng(seed) {
    let s = seed >>> 0;
    return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
  }
  const lerp = (a, b, k) => a + (b - a) * k;

  function sky(ctx, w, h, stops) {
    const g = ctx.createLinearGradient(0, 0, 0, h);
    stops.forEach(([o, c]) => g.addColorStop(o, c));
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  }
  const clear = (c) => c.replace(/rgba?\(([^,]+),([^,]+),([^,)]+)(,[^)]*)?\)/, 'rgba($1,$2,$3,0)');
  function glow(ctx, x, y, r, color, alpha = 1) {
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, color);
    g.addColorStop(0.35, color.replace(/,[^,)]*\)$/, ',.45)').replace(/^rgb\(/, 'rgba('));
    g.addColorStop(1, clear(color));
    ctx.globalAlpha = alpha;
    ctx.fillStyle = g;
    ctx.fillRect(x - r, y - r, r * 2, r * 2);
    ctx.globalAlpha = 1;
  }
  function ridge(ctx, w, h, base, amp, rough, seed, fill) {
    const r = rng(seed);
    const n = 9, pts = [];
    for (let i = 0; i <= n; i++) pts.push([(i / n) * w, base + (r() - 0.5) * amp]);
    ctx.beginPath();
    ctx.moveTo(0, h);
    ctx.lineTo(pts[0][0], pts[0][1]);
    for (let i = 0; i < n; i++) {
      const [x0, y0] = pts[i], [x1, y1] = pts[i + 1];
      const steps = 40;
      for (let s = 1; s <= steps; s++) {
        const k = s / steps, sk = (1 - Math.cos(k * Math.PI)) / 2;
        const x = lerp(x0, x1, k);
        const y = lerp(y0, y1, sk) + Math.sin(x * 0.013 + seed) * rough + Math.sin(x * 0.047 + seed * 3) * rough * 0.35;
        ctx.lineTo(x, y);
      }
    }
    ctx.lineTo(w, h);
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
  }
  function haze(ctx, w, y0, y1, color) {
    const g = ctx.createLinearGradient(0, y0, 0, y1);
    g.addColorStop(0, clear(color));
    g.addColorStop(0.65, color);
    g.addColorStop(1, clear(color));
    ctx.fillStyle = g;
    ctx.fillRect(0, y0, w, y1 - y0);
  }
  function stars(ctx, w, h, n, seed, maxY) {
    const r = rng(seed);
    for (let i = 0; i < n; i++) {
      const x = r() * w, y = r() * h * maxY, s = r() * 1.4 + 0.3;
      ctx.globalAlpha = 0.25 + r() * 0.7;
      ctx.fillStyle = '#fff';
      ctx.beginPath();
      ctx.arc(x, y, s * (w / 1920), 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
  }
  function grain(ctx, w, h, amount = 10) {
    const img = ctx.getImageData(0, 0, w, h), d = img.data;
    let s = 1234567;
    for (let i = 0; i < d.length; i += 4) {
      s = (s * 1103515245 + 12345) & 0x7fffffff;
      const n = ((s >> 16) / 32768 - 0.5) * amount;
      d[i] += n; d[i + 1] += n; d[i + 2] += n;
    }
    ctx.putImageData(img, 0, 0);
  }
  function blobs(ctx, w, h, list) {
    ctx.save();
    ctx.filter = `blur(${Math.round(w / 14)}px)`;
    for (const [x, y, r, c, a] of list) {
      ctx.globalAlpha = a ?? 0.9;
      ctx.fillStyle = c;
      ctx.beginPath();
      ctx.arc(x * w, y * h, r * w, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();
  }

  const P = {
    dunes(ctx, w, h) {
      sky(ctx, w, h, [[0, '#f6d8b8'], [0.45, '#f3b58a'], [0.7, '#d98a6a'], [1, '#7a4a52']]);
      glow(ctx, w * 0.68, h * 0.42, h * 0.5, 'rgba(255,240,210,.95)');
      glow(ctx, w * 0.68, h * 0.42, h * 0.09, 'rgba(255,252,240,1)');
      const L = [[0.6, '#e9a37c', 1], [0.68, '#d68663', 2], [0.77, '#b8684f', 3], [0.88, '#8c4b3f', 4]];
      L.forEach(([b, c, s]) => ridge(ctx, w, h, h * b, h * 0.12, h * 0.025, s * 7, c));
    },
    alpine(ctx, w, h) {
      sky(ctx, w, h, [[0, '#9fb7d8'], [0.5, '#e8d6d0'], [0.75, '#f6e2cf'], [1, '#f2d3c0']]);
      glow(ctx, w * 0.3, h * 0.55, h * 0.6, 'rgba(255,236,214,.8)');
      const L = [[0.5, '#a6b3cd', 0.3], [0.58, '#8796b6', 0.22], [0.67, '#6a7a9c', 0.16], [0.78, '#4d5b7d', 0.12], [0.9, '#323d5a', 0.08]];
      L.forEach(([b, c, a], i) => { ridge(ctx, w, h, h * b, h * a, h * 0.03, 11 + i * 5, c); haze(ctx, w, h * (b - 0.12), h * (b + 0.06), 'rgba(240,226,220,.24)'); });
    },
    mist(ctx, w, h) {
      sky(ctx, w, h, [[0, '#ece6f6'], [1, '#d9e3f5']]);
      blobs(ctx, w, h, [[0.2, 0.25, 0.3, '#c9b8f2'], [0.8, 0.2, 0.28, '#f5c6d8'], [0.55, 0.75, 0.32, '#b9d4f5'], [0.1, 0.85, 0.2, '#f6dcc4'], [0.9, 0.8, 0.22, '#c6e9df']]);
    },
    aurora(ctx, w, h) {
      sky(ctx, w, h, [[0, '#050816'], [0.6, '#0b1430'], [1, '#101c33']]);
      stars(ctx, w, h, 900, 5, 0.75);
      ctx.save();
      ctx.filter = `blur(${Math.round(w / 60)}px)`;
      ctx.globalCompositeOperation = 'lighter';
      const bands = [['rgba(80,255,180,.55)', 0.38, 0], ['rgba(90,160,255,.4)', 0.3, 2], ['rgba(190,110,255,.35)', 0.46, 4]];
      for (const [c, y, ph] of bands) {
        for (let x = 0; x < w; x += w / 240) {
          const yy = h * y + Math.sin(x / w * 6 + ph) * h * 0.08 + Math.sin(x / w * 17 + ph) * h * 0.02;
          const g = ctx.createLinearGradient(0, yy - h * 0.18, 0, yy + h * 0.04);
          g.addColorStop(0, 'rgba(0,0,0,0)'); g.addColorStop(0.75, c); g.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = g;
          ctx.fillRect(x, yy - h * 0.18, w / 200, h * 0.22);
        }
      }
      ctx.restore();
      ridge(ctx, w, h, h * 0.8, h * 0.08, h * 0.02, 9, '#060b17');
      ridge(ctx, w, h, h * 0.88, h * 0.06, h * 0.015, 3, '#03060d');
    },
    ocean(ctx, w, h) {
      sky(ctx, w, h, [[0, '#86a8d6'], [0.45, '#f2c5b5'], [0.56, '#fbe2c6'], [0.561, '#6f8fb8'], [1, '#1f3557']]);
      glow(ctx, w * 0.5, h * 0.53, h * 0.35, 'rgba(255,236,206,.9)');
      glow(ctx, w * 0.5, h * 0.53, h * 0.06, 'rgba(255,250,236,1)');
      const r = rng(3);
      for (let i = 0; i < 260; i++) {
        const y = lerp(h * 0.565, h, Math.pow(r(), 1.6));
        const spread = (y - h * 0.56) * 0.5 + w * 0.01;
        const x = w * 0.5 + (r() - 0.5) * spread * 2;
        ctx.globalAlpha = 0.25 + r() * 0.5;
        ctx.fillStyle = '#ffe9cc';
        ctx.fillRect(x, y, w * (0.01 + r() * 0.04), Math.max(1, h * 0.002));
      }
      ctx.globalAlpha = 1;
    },
    sakura(ctx, w, h) {
      sky(ctx, w, h, [[0, '#fbe3ea'], [0.6, '#f7cfd9'], [1, '#e9a9bb']]);
      glow(ctx, w * 0.75, h * 0.3, h * 0.5, 'rgba(255,250,246,.9)');
      [[0.66, '#eeb7c6', 4], [0.74, '#e09bb0', 8], [0.84, '#c97c96', 12], [0.94, '#a65f7b', 15]].forEach(([b, c, s]) => ridge(ctx, w, h, h * b, h * 0.1, h * 0.01, s, c));
      const r = rng(21);
      for (let i = 0; i < 160; i++) {
        const x = r() * w, y = r() * h, s = (4 + r() * 8) * (w / 1920);
        ctx.save();
        ctx.translate(x, y); ctx.rotate(r() * Math.PI);
        ctx.globalAlpha = 0.35 + r() * 0.5;
        ctx.fillStyle = r() > 0.5 ? '#fff4f7' : '#f8c2d2';
        ctx.beginPath(); ctx.ellipse(0, 0, s, s * 0.6, 0, 0, Math.PI * 2); ctx.fill();
        ctx.restore();
      }
    },
    forest(ctx, w, h) {
      sky(ctx, w, h, [[0, '#cfdcd6'], [0.6, '#e6e7d8'], [1, '#bfcbbf']]);
      glow(ctx, w * 0.6, h * 0.35, h * 0.5, 'rgba(255,250,232,.8)');
      const layers = [['#a9bcb2', 0.55, 0.16], ['#7f9a8e', 0.65, 0.2], ['#58776c', 0.76, 0.24], ['#33524b', 0.88, 0.3]];
      layers.forEach(([c, base, size], li) => {
        const r = rng(40 + li);
        ctx.fillStyle = c;
        ctx.fillRect(0, h * base, w, h);
        for (let x = -50; x < w + 50; x += w * 0.012 + r() * w * 0.02) {
          const th = h * size * (0.5 + r() * 0.7), tw = th * 0.32;
          ctx.beginPath(); ctx.moveTo(x, h * base - th); ctx.lineTo(x - tw / 2, h * base + 2); ctx.lineTo(x + tw / 2, h * base + 2); ctx.closePath(); ctx.fill();
        }
        haze(ctx, w, h * (base - 0.12), h * (base + 0.02), 'rgba(226,232,222,.35)');
      });
    },
    graphite(ctx, w, h) {
      sky(ctx, w, h, [[0, '#17171a'], [1, '#0b0b0d']]);
      blobs(ctx, w, h, [[0.78, 0.2, 0.25, '#3a3a44', 0.8], [0.15, 0.85, 0.22, '#2a2c35', 0.7]]);
      ctx.save();
      ctx.globalCompositeOperation = 'lighter';
      const g = ctx.createLinearGradient(w * 0.35, 0, w * 0.65, h);
      g.addColorStop(0, 'rgba(255,255,255,0)'); g.addColorStop(0.5, 'rgba(255,255,255,.05)'); g.addColorStop(1, 'rgba(255,255,255,0)');
      ctx.fillStyle = g; ctx.fillRect(0, 0, w, h);
      ctx.restore();
    },
    cream(ctx, w, h) {
      sky(ctx, w, h, [[0, '#fffdf0'], [1, '#f7f0d8']]);
      blobs(ctx, w, h, [[0.82, 0.18, 0.2, '#ffe2b8', 0.8], [0.18, 0.82, 0.24, '#e7e9ff', 0.7], [0.5, 0.5, 0.12, '#fff7d6', 0.6]]);
    },
    neoncat(ctx, w, h) {
      sky(ctx, w, h, [[0, '#07060d'], [1, '#0d0a18']]);
      blobs(ctx, w, h, [[0.3, 0.3, 0.22, '#6d4aff', 0.55], [0.75, 0.7, 0.24, '#f4a98a', 0.35], [0.5, 0.95, 0.3, '#b28cff', 0.35]]);
    }
  };
  const LIST = [
    ['dunes', 'Desert dusk'], ['alpine', 'Alpine morning'], ['mist', 'Lavender mist'], ['aurora', 'Aurora'], ['ocean', 'Calm sea'],
    ['sakura', 'Sakura hills'], ['forest', 'Misty forest'], ['graphite', 'Graphite'], ['cream', 'Cream'], ['neoncat', 'Neon']
  ];


  window.WALLPAPERS = LIST.map(([id, name]) => ({ id, name }));
  window.paint = async (id, w, h, quality = 0.92) => {
    const c = document.createElement('canvas');
    c.width = w; c.height = h;
    const ctx = c.getContext('2d');
    const fn = P[id] || P.mist;
    fn(ctx, w, h);
    grain(ctx, w, h, id === 'graphite' || id === 'aurora' || id === 'neoncat' ? 6 : 9);
    return c.toDataURL('image/jpeg', quality);
  };
})();
window.__TAURI__.event.listen('wallgen:paint', async (e) => {
  const r = e.payload;
  let url = '';
  try { url = await window.paint(r.id, r.w, r.h, r.q); } catch {}
  window.__TAURI__.core.invoke('hd', { ch: 'wallgen:done', args: [r.req, url] });
});
window.__TAURI__.core.invoke('hd', { ch: 'wallgen:ready', args: [window.WALLPAPERS] });

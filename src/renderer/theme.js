(function () {
  const PRESETS = [
    { id: 'soft', name: 'Soft', accent: '#8cc4d0', base: '#121216', g1: '#d8dbe6', g2: '#3a3f52', g3: '#8f97b3', soft: true, backdrop: 'wallpaper', animate: false },
    { id: 'paper', name: 'Paper', accent: '#c8a46a', base: '#16130f', g1: '#fff4dc', g2: '#5b4a33', g3: '#c9b48c', soft: true, backdrop: 'wallpaper', animate: false },
    { id: 'nebula', name: 'Nebula', accent: '#9d7bff', base: '#040308', g1: '#f4a98a', g2: '#6d4aff', g3: '#b28cff' },
    { id: 'emerald', name: 'Emerald', accent: '#19d38a', base: '#03080a', g1: '#8ff5cf', g2: '#0f7d58', g3: '#1b6b8a' },
    { id: 'ocean', name: 'Ocean', accent: '#38bdf8', base: '#03060c', g1: '#a5f3fc', g2: '#1d4ed8', g3: '#22d3ee' },
    { id: 'sunset', name: 'Sunset', accent: '#fb923c', base: '#0a0405', g1: '#fde68a', g2: '#e11d48', g3: '#f97316' },
    { id: 'sakura', name: 'Sakura', accent: '#f9a8d4', base: '#0a0409', g1: '#ffe4ec', g2: '#be185d', g3: '#f472b6' },
    { id: 'aurora', name: 'Aurora', accent: '#5eead4', base: '#020809', g1: '#bef264', g2: '#0d9488', g3: '#8b5cf6' },
    { id: 'crimson', name: 'Crimson', accent: '#f43f5e', base: '#090304', g1: '#fecdd3', g2: '#9f1239', g3: '#e11d48' },
    { id: 'midnight', name: 'Midnight', accent: '#818cf8', base: '#03040b', g1: '#c7d2fe', g2: '#1e1b4b', g3: '#4338ca' },
    { id: 'rosegold', name: 'Rose Gold', accent: '#f0b49e', base: '#0a0606', g1: '#ffe7d6', g2: '#9d4b5b', g3: '#e7a38f' },
    { id: 'graphite', name: 'Graphite', accent: '#a3a3a3', base: '#070707', g1: '#d4d4d4', g2: '#262626', g3: '#525252' },
    { id: 'mono', name: 'Mono', accent: '#e5e7eb', base: '#050505', g1: '#ffffff', g2: '#3f3f46', g3: '#a1a1aa' },
    { id: 'oled', name: 'AMOLED', accent: '#c7d9ff', base: '#000000', g1: '#000000', g2: '#000000', g3: '#000000', animate: false },
    { id: 'liquid', name: 'Liquid Glass', accent: '#9ce9ff', base: '#061420', g1: '#e2f8ff', g2: '#5266c2', g3: '#28cfce', glass: true, animate: true },
    { id: 'glass', name: 'Glass', accent: '#c4b5fd', base: '#07070c', g1: '#e0e7ff', g2: '#4c1d95', g3: '#0ea5e9', glass: true }
  ];
  const DEFAULT = { ...PRESETS[0], glass: false, animate: false, speed: 1, image: false, imageDim: 0.5, imageBlur: 0, imageVer: 0 };

  function luminance(hex) {
    const n = parseInt(hex.slice(1), 16);
    const c = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
      v /= 255;
      return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  }

  let current = null;
  let imgVer = -1;

  function ensureBg() {
    if (!document.body.dataset.themeBg) return null;
    let bg = document.getElementById('themeBg');
    if (!bg) {
      bg = document.createElement('div');
      bg.id = 'themeBg';
      bg.innerHTML = '<div class="tb-img"></div><i class="b1"></i><i class="b2"></i><i class="b3"></i><div class="tb-vignette"></div>';
      document.body.prepend(bg);
    }
    return bg;
  }

  async function apply(t) {
    t = { ...DEFAULT, ...(t || {}) };
    current = t;
    const r = document.documentElement.style;
    r.setProperty('--accent', t.accent);
    r.setProperty('--on-accent', luminance(t.accent) > 0.45 ? '#0b0b10' : '#ffffff');
    r.setProperty('--base', t.base);
    r.setProperty('--g1', t.g1);
    r.setProperty('--g2', t.g2);
    r.setProperty('--g3', t.g3);
    r.setProperty('--speed', Math.max(0.2, Math.min(3, Number(t.speed) || 1)));
    r.setProperty('--img-dim', t.imageDim);
    r.setProperty('--img-blur', (t.imageBlur || 0) + 'px');
    document.documentElement.classList.toggle('no-anim-bg', !t.animate);
    document.documentElement.classList.toggle('glass', !!t.glass);
    document.documentElement.classList.toggle('soft', !!t.soft);

    // The desktop shell has an opaque background. Avoid decoding a hidden wallpaper.
    if (document.getElementById('rail')) return;
    const bg = ensureBg();
    if (!bg) return;
    const wantDesk = !t.image && t.backdrop === 'wallpaper';
    bg.classList.toggle('desk', wantDesk);
    if (wantDesk) {
      if (!deskUrl) await loadDesk();
      bg.querySelector('.tb-img').style.backgroundImage = deskUrl ? `url("${deskUrl}")` : '';
      bg.classList.toggle('has-img', !!deskUrl);
      imgVer = -2;
      return;
    }
    if (imgVer === -2) { imgVer = -1; bg.querySelector('.tb-img').style.backgroundImage = ''; bg.classList.remove('has-img'); }
    if (t.image && t.imageVer !== imgVer) {
      imgVer = t.imageVer;
      const url = await window.hd.themeImage();
      bg.querySelector('.tb-img').style.backgroundImage = url ? `url("${url}")` : '';
      bg.classList.toggle('has-img', !!url);
    } else if (!t.image) {
      imgVer = -1;
      bg.querySelector('.tb-img').style.backgroundImage = '';
      bg.classList.remove('has-img');
    }
  }

  let deskUrl = null;
  async function loadDesk() {
    try { deskUrl = window.hd && window.hd.desktopImage ? await window.hd.desktopImage() : null; } catch { deskUrl = null; }
  }
  if (window.hd && window.hd.onDesktopChanged) window.hd.onDesktopChanged(async () => { await loadDesk(); if (current) { imgVer = -1; apply(current); } });

  window.Theme = { PRESETS, DEFAULT, apply, get: () => current };
})();

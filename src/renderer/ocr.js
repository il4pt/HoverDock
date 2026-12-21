const $ = (id) => document.getElementById(id);
let start = null, sent = false;
const rect = (e) => ({ x: Math.min(start.x, e.clientX), y: Math.min(start.y, e.clientY), w: Math.abs(e.clientX - start.x), h: Math.abs(e.clientY - start.y) });
function done(r) {
  if (sent) return;
  sent = true;
  hd.ocrDone(r);
}
addEventListener('pointerdown', (e) => {
  if (e.button !== 0) return done(null);
  start = { x: e.clientX, y: e.clientY };
  document.body.setPointerCapture(e.pointerId);
  $('hint').hidden = true;
});
addEventListener('pointermove', (e) => {
  if (!start) return;
  const r = rect(e), s = $('box').style;
  $('shade').style.display = 'none';
  Object.assign(s, { display: 'block', left: r.x + 'px', top: r.y + 'px', width: r.w + 'px', height: r.h + 'px' });
});
addEventListener('pointerup', (e) => { if (start) done(rect(e)); });
addEventListener('contextmenu', (e) => e.preventDefault());
addEventListener('keydown', (e) => { if (e.key === 'Escape') done(null); });
addEventListener('blur', () => { if (!start) done(null); });
requestAnimationFrame(() => requestAnimationFrame(() => hd.ocrReady()));
// A hidden window may not get frames, so do not depend on them.
setTimeout(() => hd.ocrReady(), 250);

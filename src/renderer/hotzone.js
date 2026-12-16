let last = null;
let entered = false;
let dragDepth = 0;

document.addEventListener('mousemove', (e) => {
  const now = performance.now();
  const speed = last ? Math.abs(e.screenX - last.x) / Math.max(1, now - last.t) : 0;
  last = { x: e.screenX, t: now };
  if (entered) return;
  entered = true;
  if (speed > 1.6) hd.hz({ type: 'pass' });
  else hd.hz({ type: 'enter' });
});
document.addEventListener('mouseleave', () => { entered = false; last = null; });
document.addEventListener('mousedown', () => hd.hz({ type: 'enter' }));

const hasFiles = (e) => e.dataTransfer && Array.from(e.dataTransfer.types || []).includes('Files');
document.addEventListener('dragenter', (e) => {
  if (!hasFiles(e)) return;
  e.preventDefault();
  if (dragDepth++ === 0) hd.hz({ type: 'drag-enter' });
});
document.addEventListener('dragover', (e) => {
  if (!hasFiles(e)) return;
  e.preventDefault();
  e.dataTransfer.dropEffect = 'copy';
});
document.addEventListener('dragleave', (e) => {
  if (!hasFiles(e)) return;
  if (--dragDepth <= 0) { dragDepth = 0; hd.hz({ type: 'drag-leave' }); }
});
document.addEventListener('drop', (e) => {
  e.preventDefault();
  dragDepth = 0;
  hd.hz({ type: 'drop', paths: Array.from(e.dataTransfer.files || []).map(hd.pathOf).filter(Boolean) });
});

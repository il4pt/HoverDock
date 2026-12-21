const $ = (id) => document.getElementById(id);
const view = $('view');
let cfg = { text: '', speed: 40, size: 30 };
let playing = false, last = 0, at = 0;

function icons() {
  $('play').innerHTML = Icon(playing ? 'pause' : 'play');
  $('restart').innerHTML = Icon('refresh');
  $('slower').innerHTML = Icon('minus');
  $('faster').innerHTML = Icon('plus');
  $('close').innerHTML = Icon('x');
}
function draw(v) {
  cfg = { ...cfg, ...v };
  if ($('text').textContent !== cfg.text) $('text').textContent = cfg.text;
  $('text').style.fontSize = cfg.size + 'px';
  $('speed').textContent = cfg.speed;
  $('empty').hidden = !!cfg.text.trim();
}
function play(on) {
  playing = on && !!cfg.text.trim();
  last = 0;
  at = view.scrollTop;
  icons();
  if (playing) requestAnimationFrame(step);
}
function step(now) {
  if (!playing) return;
  // The speed is in pixels per second. The position is kept here, because scrollTop rounds it.
  if (last) at += ((now - last) / 1000) * cfg.speed;
  last = now;
  view.scrollTop = at;
  if (view.scrollTop + view.clientHeight >= view.scrollHeight - 1) return play(false);
  requestAnimationFrame(step);
}
const speed = (d) => hd.prompterSave({ speed: Math.max(10, Math.min(160, cfg.speed + d)) }).then(draw);
const actions = { play: () => play(!playing), restart: () => { view.scrollTop = 0; at = 0; }, slower: () => speed(-5), faster: () => speed(5), close: () => hd.prompterClose() };
for (const [id, run] of Object.entries(actions)) $(id).onclick = (e) => { run(); e.currentTarget.blur(); };
addEventListener('keydown', (e) => {
  const run = { ' ': actions.play, Escape: actions.close, ArrowUp: actions.faster, ArrowDown: actions.slower, Home: actions.restart }[e.key];
  if (!run) return;
  e.preventDefault();
  run();
});
view.addEventListener('wheel', () => setTimeout(() => (at = view.scrollTop)), { passive: true });
$('drag').onpointerdown = () => window.__TAURI__.webviewWindow.getCurrentWebviewWindow().startDragging().catch(() => {});
hd.onPrompter(draw);
hd.prompter().then((v) => { draw(v); icons(); view.focus(); });
icons();

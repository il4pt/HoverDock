const $ = (s) => document.querySelector(s);
const catEl = $('#cat'), box = $('#box');
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let cx = -160, cy = 0;

function place(x, y) { cx = x; cy = y; catEl.style.transform = `translate(${x}px, ${y}px) translate(-50%, -100%)`; }

async function walkTo(x, y, speed) {
  const dist = Math.hypot(x - cx, y - cy);
  if (dist < 4) return;
  const ms = Math.max(220, (dist / speed) * 1000);
  catEl.classList.toggle('left', x < cx);
  const from = `translate(${cx}px, ${cy}px) translate(-50%, -100%)`, to = `translate(${x}px, ${y}px) translate(-50%, -100%)`;
  const a = catEl.animate([{ transform: from }, { transform: to }], { duration: ms, easing: 'cubic-bezier(.45, .05, .4, 1)', fill: 'forwards' });
  await a.finished;
  place(x, y);
  a.cancel();
}

let count = 0;
function bump() {
  count++;
  $('#count').textContent = count;
  box.classList.remove('gulp');
  void box.offsetWidth;
  box.classList.add('gulp');
}

function fly(item, x, y, mouth, ms = 620) {
  const img = document.createElement('img');
  img.className = 'fly';
  if (item.icon) img.src = item.icon;
  document.body.appendChild(img);
  const poof = document.createElement('i');
  poof.className = 'poof';
  poof.style.transform = `translate(${x}px, ${y}px)`;
  document.body.appendChild(poof);
  setTimeout(() => poof.remove(), 520);
  const peak = Math.min(y, mouth.y) - 140;
  const frames = [];
  for (let k = 0; k <= 12; k++) {
    const t = k / 12;
    const px = x + (mouth.x - x) * t;
    const py = (1 - t) * (1 - t) * y + 2 * (1 - t) * t * peak + t * t * mouth.y;
    frames.push({ transform: `translate(${px}px, ${py}px) rotate(${t * 300}deg) scale(${1 - t * 0.55})`, opacity: t > 0.92 ? 0 : 1 });
  }
  return img.animate(frames, { duration: ms, easing: 'linear', fill: 'forwards' }).finished.then(() => { img.remove(); bump(); });
}

function route(items, sx, sy) {
  const left = items.slice(), out = [];
  let x = sx, y = sy;
  while (left.length) {
    let best = 0, bd = Infinity;
    left.forEach((it, i) => { const d = Math.hypot(it.x - x, it.y - y); if (d < bd) { bd = d; best = i; } });
    const it = left.splice(best, 1)[0];
    out.push(it);
    x = it.x; y = it.y;
  }
  return out;
}

hd.onTidyPlan(async ({ items, floor }) => {
  const W = innerWidth;
  const placed = items.filter((i) => Number.isFinite(i.x) && Number.isFinite(i.y));
  const rest = items.filter((i) => !placed.includes(i));
  const right = placed.length ? Math.max(...placed.map((i) => i.x)) : W / 2 - 200;
  const bx = Math.round(Math.max(110, Math.min(W - 110, right + 190))), by = floor - 16;
  const mouth = { x: bx, y: by - 96 };
  box.style.setProperty('--bx', bx + 'px');
  box.style.setProperty('--by', by + 'px');
  $('#countTxt').textContent = items.length === 1 ? 'file' : 'files';

  place(-120, floor - 10);
  box.classList.add('in');
  await wait(450);

  const speed = Math.max(700, Math.min(2200, placed.length * 120));
  const flights = [];
  for (const it of route(placed, cx, cy)) {
    const side = it.x - 74 > 20 ? -1 : 1;
    await walkTo(it.x + side * 64, it.y + 46, speed);
    catEl.classList.toggle('left', side > 0);
    catEl.classList.remove('pounce');
    void catEl.offsetWidth;
    catEl.classList.add('pounce');
    await wait(120);
    if (await hd.tidyPick(it.i)) flights.push(fly(it, it.x, it.y, mouth));
    await wait(placed.length > 12 ? 90 : 180);
  }
  await walkTo(bx - 120, by, speed);
  catEl.classList.remove('left');
  for (const it of rest) {
    if (await hd.tidyPick(it.i)) flights.push(fly(it, bx + (Math.random() * 120 - 60), -40, mouth, 520));
    await wait(110);
  }
  await Promise.all(flights);
  await wait(250);
  box.classList.add('closed');
  await wait(1700);
  document.body.classList.add('out');
  await wait(480);
  hd.tidyDone();
});

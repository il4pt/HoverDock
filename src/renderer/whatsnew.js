const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
$('#close').innerHTML = Icon('x');

function item(it, i) {
  return `<div class="wn-item" style="animation-delay:${Math.min(i, 10) * 60}ms"><span class="wn-ic">${Icon(it.icon || 'sparkle')}</span><div><b>${esc(it.title)}</b><span>${esc(it.text)}</span></div></div>`;
}

hd.whatsNew().then((d) => {
  $('#ver').textContent = 'HoverDock ' + (d.version || '');
  const main = d.releases[0];
  $('#sub').textContent = main ? main.title : '';
  let html = main ? main.items.map(item).join('') : '';
  const archive = new Map([...d.releases.slice(1), ...(d.older || [])]
    .filter(r => r.version !== main?.version).map(r=>[r.version,r]));
  if (archive.size) html += '<details class="wn-history"><summary>Previous versions</summary>';
  for (const r of archive.values()) {
    html += '<details><summary>HoverDock ' + esc(r.version) + '<span>' + esc(r.title) + '</span></summary>' +
      r.items.map(item).join('') + '</details>';
  }
  if (archive.size) html += '</details>';
  $('#list').innerHTML = html;
});

const close = () => hd.whatsNewClose();
$('#ok').onclick = close;
$('#close').onclick = close;
$('#changelog').onclick = () => hd.whatsNewChangelog();
addEventListener('keydown', (e) => { if (e.key === 'Escape') close(); });
$('#ok').focus({preventScroll:true});

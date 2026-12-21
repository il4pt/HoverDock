/* Picking a shortcut: Esc keeps the old one, Backspace removes it. */
const KEY_NAMES = { ' ': 'Space', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right' };
const CODE_NAMES = { Comma: ',', Period: '.', Slash: '/', Semicolon: ';', Quote: "'", BracketLeft: '[', BracketRight: ']', Backslash: '\\', Minus: '-', Equal: '=', Backquote: '`' };
let stopCapture = null;
function captureKeys(btn, back, save) {
  if (stopCapture) stopCapture();
  btn.classList.add('listening');
  btn.innerHTML = '<span>Press keys…</span>';
  // Registered shortcuts never reach this page, so they rest until the new keys are known.
  hd.keysPause(true);
  const end = (then) => {
    window.removeEventListener('keydown', onKey, true);
    window.removeEventListener('blur', cancel);
    stopCapture = null;
    btn.classList.remove('listening');
    hd.keysPause(false).then(then);
  };
  const cancel = () => end(back);
  const onKey = (e) => {
    e.preventDefault();
    e.stopPropagation();
    if (['Control', 'Alt', 'Shift', 'Meta', 'AltGraph'].includes(e.key)) return;
    if (e.key === 'Escape') return cancel();
    if (e.key === 'Backspace' || e.key === 'Delete') return end(() => save(''));
    const mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(Boolean);
    // Ctrl + Alt can type another character, so letters and digits come from the physical key.
    let key = KEY_NAMES[e.key] || CODE_NAMES[e.code] || (e.key.length === 1 ? e.key.toUpperCase() : e.key);
    if (/^F\d{1,2}$/.test(e.code)) key = e.code;
    else if (/^Key[A-Z]$/.test(e.code)) key = e.code.slice(3);
    else if (/^Digit\d$/.test(e.code)) key = e.code.slice(5);
    if (!/^F\d{1,2}$/.test(key) && !mods.some((m) => m !== 'Shift')) {
      cancel();
      return alert('Use a modifier like Ctrl or Alt, or an F key.');
    }
    end(() => save([...mods, key].join('+')));
  };
  stopCapture = cancel;
  window.addEventListener('keydown', onKey, true);
  window.addEventListener('blur', cancel);
}

const KEY_LABELS = {
  island: 'Open / close the island', palette: 'Command palette', wheel: 'Quick wheel', clipboard: 'Clipboard history',
  ocr: 'Copy text from the screen', play: 'Play or pause', tasks: 'Tasks', focus: 'Focus timer',
  assistant: 'Assistant', shelf: 'File shelf', prompter: 'Prompter', awake: 'Keep awake'
};
function renderKeys(list) {
  if (!Array.isArray(list)) return;
  for (const n of $$('[data-keys]')) {
    const k = list.find((x) => x.id === n.dataset.keys);
    n.innerHTML = k && k.keys ? keysHtml(k.keys) : '';
    n.closest('.key-chip')?.toggleAttribute('hidden', !n.innerHTML);
  }
  const box = $('#keyList');
  box.replaceChildren();
  for (const k of list) {
    const row = document.createElement('div');
    row.className = 'set';
    row.innerHTML = '<div><b></b><span class="key-note"></span></div><div class="key-set"><button class="icon-btn" title="Reset"></button><button class="hotkey"></button></div>';
    row.querySelector('b').textContent = KEY_LABELS[k.id] || k.id;
    const note = row.querySelector('.key-note');
    note.textContent = k.taken ? 'Another app already uses these keys' : k.types ? `These keys also type ${k.types} on your keyboard` : '';
    note.hidden = !note.textContent;
    const [reset, btn] = row.querySelectorAll('button');
    reset.innerHTML = Icon('refresh');
    reset.style.visibility = k.keys === k.default ? 'hidden' : '';
    btn.innerHTML = keysHtml(k.keys);
    btn.setAttribute('aria-label', KEY_LABELS[k.id] || k.id);
    const save = (keys) => hd.keysSet({ id: k.id, keys }).then(renderKeys, (e) => { renderKeys(list); alert(String(e)); });
    reset.onclick = () => save(k.default);
    btn.onclick = () => captureKeys(btn, () => renderKeys(list), save);
    box.append(row);
  }
}
hd.onKeys(renderKeys);
hd.keys().then(renderKeys);
$('#keysReset').onclick = () => hd.keysReset().then(renderKeys);

const test = require('node:test');
const assert = require('node:assert/strict');
const { readdirSync } = require('node:fs');
const { translator, LOCALES } = require('../src/renderer/i18n.js');

const load = (code) => require(`../src/renderer/lang/${code}.js`);
const pairs = (code) => load(code).split('\n').filter((l) => l.indexOf('|') > 0).map((l) => l.split('|'));
const t = translator(load('tr'));
const codes = Object.keys(LOCALES).filter((c) => c !== 'en');

test('every language has a dictionary', () => {
  assert.deepEqual(readdirSync(require('node:path').join(__dirname, '../src/renderer/lang')).sort(), codes.map((c) => c + '.js').sort());
});

for (const code of codes) test(code + ': complete pairs that stay as they are when read again', () => {
  const seen = new Set(), find = translator(load(code));
  for (const p of pairs(code)) {
    assert.equal(p.length, 2, p.join('|'));
    assert(!seen.has(p[0]), 'twice: ' + p[0]);
    seen.add(p[0]);
    const slots = (p[0].match(/\{#?\}/g) || []).length;
    for (const [, i] of p[1].matchAll(/\{=?(\d)\}/g)) assert(Number(i) >= 1 && Number(i) <= slots, p.join('|'));
    if (!p[0].includes('{')) assert.equal(find(p[1], false), p[1], 'translated twice: ' + p.join('|'));
  }
  assert.deepEqual(pairs('tr').map((p) => p[0]).filter((k) => !seen.has(k)), [], 'missing');
  assert.equal(seen.size, pairs('tr').length, 'no extra lines');
});

test('exact, spaced, numbered and joined text', () => {
  assert.equal(t('Settings'), 'Ayarlar');
  assert.equal(t('\n  Cancel '), '\n  Vazgeç ');
  assert.equal(t('5m ago', false), '5 dk önce');
  assert.equal(t('Resets in 2h 5m', false), '2 sa 5 dk sonra sıfırlanır');
  assert.equal(t('Due Tomorrow', false), 'Bitiş: Yarın');
  assert.equal(t('3m ago · pinned', false), '3 dk önce · sabit');
  assert.equal(t('Claude Code wants to use Edit', false), 'Claude Code Edit kullanmak istiyor');
  assert.equal(t('January 2027', false), 'Ocak 2027');
});

test('sentences that only look like a pattern are left alone', () => {
  for (const s of ['May be late', 'Open the door', 'Ask {name}', 'https://hoverdock.wtf', '12:45']) assert.equal(t(s, false), s);
  assert.equal(t('Open Music'), 'Müzik sekmesini aç');
});

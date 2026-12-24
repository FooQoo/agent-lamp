// Runs board.js, a plain page script, in a small stand-in for the browser and
// checks its logic. Layout in real pixels needs a real browser.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import vm from 'node:vm';

const source = readFileSync(new URL('../board.js', import.meta.url), 'utf8');
const MINUTE = 60_000;

function open({ languages = ['en'], search = '', host = 'board.local', stored = {} } = {}) {
  const elements = new Map();
  const element = () => ({
    textContent: '', innerHTML: '', hidden: false, className: '', style: {},
    firstElementChild: { textContent: '' },
    classList: { on: new Set(), toggle(c, v) { v ? this.on.add(c) : this.on.delete(c); }, add(c) { this.on.add(c); }, remove(c) { this.on.delete(c); } },
    querySelectorAll: () => [],
    clientWidth: 1180, clientHeight: 820,
  });
  const listeners = {};
  const streams = [];
  const storage = { ...stored };
  const page = {
    URLSearchParams, Intl, Date, console, setTimeout, clearTimeout,
    setInterval: () => 0,
    navigator: { languages },
    location: { search, hostname: host, reloads: 0, reload() { this.reloads++; } },
    localStorage: { getItem: (k) => storage[k] ?? null, setItem: (k, v) => { storage[k] = v; } },
    EventSource: class { constructor(url) { this.url = url; streams.push(this); } },
    document: {
      body: element(), documentElement: {}, head: { added: [], append(e) { this.added.push(e); } },
      getElementById: (id) => elements.get(id) ?? elements.set(id, element()).get(id),
      createElement: () => ({}), elementFromPoint: () => null,
      addEventListener: (type, run) => { listeners[type] = run; },
    },
    window: { addEventListener() {} },
  };
  page.globalThis = page;
  vm.createContext(page);
  vm.runInContext(source, page);
  const run = (code) => vm.runInContext(code, page);
  return {
    page, run, streams, storage,
    get: (id) => elements.get(id),
    show: (sessions, version = '1') => streams[0].onmessage({ data: JSON.stringify({ version, now: Date.now(), sessions }) }),
    html: () => elements.get('cards').innerHTML,
    close: (id) => run(`press({ closest: (s) => s === '.close' ? { dataset: { id: ${JSON.stringify(id)} } } : null })`),
    restore: () => run("press({ closest: (s) => s === '#hidden' ? {} : null })"),
  };
}

let next = 0;
const session = (state, minutes, more = {}) => {
  const since = Date.now() - minutes * MINUTE;
  return { source: 'claude-code', session: `s${next++}`, project: 'shop', title: `Chat ${next}`, state, reason: null, detail: null, agent: null, since, startedAt: since, subagents: [], tasks: [], ...more };
};
const text = (html) => html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim();
const order = (html, names) => names.map((n) => html.indexOf(n));
const ascending = (list) => assert.deepEqual(list, [...list].sort((a, b) => a - b));

test('the device decides the language, and ?lang= overrides it', () => {
  const lang = (languages, search) => open({ languages, search }).run('lang');
  assert.equal(lang(['ja-JP', 'en']), 'ja');
  assert.equal(lang(['fr', 'ja']), 'ja');
  assert.equal(lang(['fr']), 'en');
  assert.equal(lang(['ja'], '?lang=en'), 'en');
  assert.equal(lang(['ja'], '?lang=constructor'), 'ja');
});

test('every language has the same words, and every reason has some', () => {
  const { run } = open();
  const keys = (o, at = '') => Object.entries(o).flatMap(([k, v]) => (typeof v === 'object' ? keys(v, `${at}${k}.`) : [at + k])).sort();
  const words = run('WORDS');
  for (const lang of Object.keys(words)) assert.deepEqual(keys(words[lang]), keys(words.en), lang);
  const rust = readFileSync(new URL('../../src/domain/event.rs', import.meta.url), 'utf8');
  const variants = rust.match(/pub enum Reason \{([\s\S]*?)\n\}/)[1].match(/^ {4}[A-Z]\w+/gm)
    .map((v) => v.trim().replace(/(?!^)[A-Z]/g, (c) => `_${c}`).toLowerCase());
  assert.deepEqual(variants.sort(), Object.keys(words.en.reason).sort());
});

test('times are short and never negative', () => {
  const { run } = open();
  for (const [ms, shown] of [[-5, '0s'], [59_999, '59s'], [MINUTE, '1m'], [59 * MINUTE, '59m'], [75 * MINUTE, '1h 15m']]) {
    assert.equal(run(`duration(${ms})`), shown);
  }
});

test('a waiting card says who waits, for what, for how long, and the total', () => {
  const b = open();
  b.show([session('waiting', 2, { title: 'Pay', reason: 'permission', detail: 'Bash', agent: 'Plan', startedAt: Date.now() - 26 * MINUTE })]);
  assert.equal(text(b.html()), '× Waiting for you · shop Claude Pay Plan: Allow Bash? 2m ago Total 26m');
});

test('a finished card keeps its total, or leaves it out when the start was not seen', () => {
  const b = open();
  const at = Date.now();
  b.show([session('done', 0, { since: at - 3 * MINUTE, startedAt: at - 10 * MINUTE })]);
  assert.match(text(b.html()), /3m ago Total 7m$/);
  b.show([session('done', 3)]);
  assert.match(text(b.html()), /3m ago$/);
});

test('a working card shows its tool and running subagents by kind', () => {
  const b = open();
  const subagents = ['Explore', 'Plan', 'Explore'].map((type) => ({ type, since: 0 }));
  b.show([session('working', 4, { source: 'antigravity', reason: 'tool', detail: 'Edit', subagents })]);
  assert.match(text(b.html()), /Agy shop · Edit Total 4m 3 subagents running \(Explore×2, Plan\)$/);
});

test('background tasks are counted by kind, next to subagents', () => {
  const line = (more, languages) => { const b = open({ languages }); b.show([session('done', 1, more)]); return text(b.html()); };
  assert.match(line({ tasks: ['shell', 'monitor', 'shell'] }), /3 background tasks \(shell×2, monitor\)/);
  assert.match(line({ tasks: ['task'] }), /1 background task$/);
  assert.match(line({ tasks: ['MCP task'], subagents: [{ type: 'Plan' }] }), /1 subagent running \(Plan\) · 1 background task \(MCP task\)/);
  assert.match(line({ tasks: ['shell'] }, ['ja']), /バックグラウンド 1 実行中（シェル）/);
});

test('a session without a name shows its folder', () => {
  const b = open();
  b.show([session('done', 1, { title: null, session: 'abcdef' })]);
  assert.match(text(b.html()), /Done · abcd Claude shop/);
});

test('names and details cannot add markup', () => {
  const b = open();
  const evil = '<img src=x onerror=alert(1)>"\'&';
  b.show([session('waiting', 1, { title: evil, project: evil, session: evil, source: evil, reason: 'unknown', detail: evil, agent: evil, subagents: [{ type: evil }], tasks: [evil] })]);
  assert.doesNotMatch(b.html(), /<img/);
});

test('the freshest stop leads, then waits before finished, dimmed ones after, work last', () => {
  const b = open();
  const s = (state, minutes, title) => session(state, minutes, { title });
  b.show([s('working', 1, 'WORK'), s('done', 9, 'OLDDONE'), s('waiting', 9, 'OLDWAIT'), s('done', 1, 'NEWDONE'), s('waiting', 2, 'NEWWAIT')]);
  ascending(order(b.html(), ['NEWWAIT', 'NEWDONE', 'OLDWAIT', 'OLDDONE', 'WORK']));
  assert.equal(b.html().match(/ aged/g).length, 2);
  assert.match(b.html(), /^<div class="line" style="flex-grow:6">/);
});

test('without a fresh stop no card is singled out', () => {
  const b = open();
  b.show([session('done', 9), session('working', 1)]);
  assert.doesNotMatch(b.html(), /flex-grow:6/);
});

test('?fresh= sets how long cards stay bright', () => {
  const b = open({ search: '?fresh=10' });
  b.show([session('waiting', 9)]);
  assert.doesNotMatch(b.html(), / aged/);
});

test('a closed card stays away until its state changes', () => {
  const b = open();
  const one = session('done', 2, { title: 'ONE' });
  const two = session('done', 3, { title: 'TWO' });
  b.show([one, two]);
  b.close(`claude-code:${one.session}`);
  assert.doesNotMatch(b.html(), /ONE/);
  assert.match(b.html(), /TWO/);
  assert.equal(b.get('hidden').hidden, false);
  assert.equal(b.get('hidden').firstElementChild.textContent, 'Show 1 hidden');
  // It survives a reload of the page.
  const again = open({ stored: b.storage });
  again.show([one, two]);
  assert.doesNotMatch(again.html(), /ONE/);
  again.show([{ ...one, state: 'waiting', since: Date.now() }, two]);
  assert.match(again.html(), /ONE/);
});

test('hidden cards can all be shown again', () => {
  const b = open();
  const one = session('done', 2);
  b.show([one]);
  b.close(`claude-code:${one.session}`);
  assert.ok(b.page.document.body.classList.on.has('empty'));
  b.restore();
  assert.ok(!b.page.document.body.classList.on.has('empty'));
  assert.equal(b.get('hidden').hidden, true);
});

test('damaged storage does not stop the board', () => {
  const b = open({ stored: { closed: '{broken' } });
  b.show([session('done', 1, { title: 'ONE' })]);
  assert.match(b.html(), /ONE/);
});

test('rows hold every card once, in order, in nearly equal lengths', () => {
  const { run } = open();
  for (let count = 0; count <= 13; count++) {
    for (let rows = 1; rows <= 5; rows++) {
      const cards = Array.from({ length: count }, (_, i) => i);
      const dealt = JSON.parse(run(`JSON.stringify(deal(${JSON.stringify(cards)}, ${rows}))`));
      assert.deepEqual(dealt.flat(), cards);
      if (count >= rows) assert.ok(Math.max(...dealt.map((r) => r.length)) - Math.min(...dealt.map((r) => r.length)) <= 1);
    }
  }
});

test('the shape of the screen decides the number of rows', () => {
  const { run } = open();
  assert.equal(run('rowsFor(1, 1180, 820)'), 1);
  assert.equal(run('rowsFor(2, 1180, 820)'), 2);
  assert.equal(run('rowsFor(6, 1180, 130)'), 1);
  assert.equal(run('rowsFor(4, 390, 844)'), 4);
});

test('names break between words, and particles stay with the word before', () => {
  const { run } = open({ languages: ['ja'] });
  assert.equal(run("breakable('画面の修正')"), '画面の<wbr>修正');
  assert.doesNotMatch(run("breakable('完了、次へ')"), /<wbr>[、へ]/);
});

test('the page reloads when the server was replaced', () => {
  const b = open();
  b.show([], '1');
  b.show([], '1');
  assert.equal(b.page.location.reloads, 0);
  b.show([], '2');
  assert.equal(b.page.location.reloads, 1);
});

test('a lost connection is said, and an empty board once it is back', () => {
  const b = open();
  assert.equal(b.get('empty').textContent, 'Connecting…');
  b.streams[0].onerror();
  assert.equal(b.get('empty').textContent, 'Cannot reach the board. Trying again…');
  b.show([]);
  assert.equal(b.get('empty').textContent, 'No sessions');
});

test('the private link goes with the stream, and only this computer gets the app', () => {
  const lan = open({ search: '?k=a%26b' });
  assert.equal(lan.streams[0].url, '/v1/stream?k=a%26b');
  assert.equal(lan.page.document.head.added.length, 0);
  assert.equal(open({ host: '127.0.0.1' }).page.document.head.added[0].href, '/manifest.webmanifest');
});

// The words of each language. To add one, copy `en` under its code.
const WORDS = {
  en: {
    state: { waiting: 'Waiting for you', done: 'Done' },
    reason: {
      thinking: () => 'Thinking',
      tool: (what) => what || 'Using a tool',
      permission: (what) => (what ? `Allow ${what}?` : 'Permission needed'),
      question: () => 'Has a question',
      plan_approval: () => 'Plan ready for approval',
      input: () => 'Needs input',
      reply: () => 'Needs a reply',
      error: (what) => `Stopped by an error${what ? `: ${what}` : ''}`,
      interrupted: () => 'Interrupted',
    },
    seconds: (n) => `${n}s`,
    minutes: (n) => `${n}m`,
    hours: (h, m) => `${h}h ${m}m`,
    ago: (time) => `${time} ago`,
    total: (time) => `Total ${time}`,
    subagents: (n, kinds) => `${n} subagent${n === 1 ? '' : 's'} running (${kinds})`,
    tasks: (n, kinds) => `${n} background task${n === 1 ? '' : 's'}${kinds ? ` (${kinds})` : ''}`,
    task: { shell: 'shell', monitor: 'monitor', workflow: 'workflow' },
    separator: ', ',
    dismiss: 'Hide until something changes',
    hidden: (n) => `Show ${n} hidden`,
    empty: 'No sessions',
    connecting: 'Connecting…',
    disconnected: 'Cannot reach the board. Trying again…',
  },
  ja: {
    state: { waiting: '待っています', done: '完了' },
    reason: {
      thinking: () => '考え中',
      tool: (what) => what || 'ツールを使用中',
      permission: (what) => (what ? `${what} の許可待ち` : '許可待ち'),
      question: () => '質問への返事待ち',
      plan_approval: () => '計画の承認待ち',
      input: () => '入力待ち',
      reply: () => '返事待ち',
      error: (what) => `エラーで停止${what ? `: ${what}` : ''}`,
      interrupted: () => '中断',
    },
    seconds: (n) => `${n}秒`,
    minutes: (n) => `${n}分`,
    hours: (h, m) => `${h}時間${m}分`,
    ago: (time) => `${time}前から`,
    total: (time) => `合計 ${time}`,
    subagents: (n, kinds) => `サブエージェント ${n} 稼働中（${kinds}）`,
    tasks: (n, kinds) => `バックグラウンド ${n} 実行中${kinds ? `（${kinds}）` : ''}`,
    task: { shell: 'シェル', monitor: '監視', workflow: 'ワークフロー' },
    separator: '・',
    dismiss: '次に動くまで隠す',
    hidden: (n) => `隠した${n}件を表示`,
    empty: 'セッションはありません',
    connecting: 'サーバーに接続しています…',
    disconnected: 'サーバーに接続できません（再接続を試みています）',
  },
};
const SOURCE = { 'claude-code': 'Claude', codex: 'Codex', antigravity: 'Agy' };
let data = { sessions: [] };
let offset = 0; // server clock - local clock
const params = new URLSearchParams(location.search);
// Burn-in protection: bright fill only for the first N minutes after stopping.
const FRESH_MS = Number(params.get('fresh') || 5) * 60_000;
const SHIFT_MS = 120_000;
// `?lang=` first, then the languages of the device that shows the board.
const lang = [params.get('lang'), ...navigator.languages]
  .map((code) => (code || '').toLowerCase().split('-')[0])
  .find((code) => Object.hasOwn(WORDS, code)) || 'en';
const words = WORDS[lang];

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

const serverNow = () => Date.now() + offset;

function duration(ms) {
  const s = Math.max(0, Math.floor(ms / 1000));
  if (s < 60) return words.seconds(s);
  const m = Math.floor(s / 60);
  if (m < 60) return words.minutes(m);
  return words.hours(Math.floor(m / 60), m % 60);
}

// "Explore×2, Plan"
function countKinds(kinds) {
  const counts = new Map();
  for (const kind of kinds) counts.set(kind, (counts.get(kind) || 0) + 1);
  return [...counts].map(([kind, n]) => (n > 1 ? `${kind}×${n}` : kind)).join(words.separator);
}

function subagentsText({ subagents }) {
  return subagents.length ? words.subagents(subagents.length, countKinds(subagents.map((a) => a.type))) : '';
}

// A tool that only tells how many there are sends the kind `task`, which adds nothing.
function tasksText({ tasks }) {
  if (!tasks.length) return '';
  const kinds = tasks.filter((kind) => kind !== 'task').map((kind) => (Object.hasOwn(words.task, kind) ? words.task[kind] : kind));
  return words.tasks(tasks.length, countKinds(kinds));
}

const badge = (source) => `<span class="source">${esc(source)}</span>`;

function whyText(s) {
  const why = Object.hasOwn(words.reason, s.reason ?? '') ? words.reason[s.reason](s.detail) : s.detail;
  return [s.agent, why].filter(Boolean).join(': ');
}

// Cards the viewer closed, on this device only: the network board stays read-only.
// A card is closed for the state it was in, so a chat that needs you comes back.
const idOf = (s) => `${s.source}:${s.session}`;
const stamp = (s) => `${s.state}@${s.since}`;
let closed = {};
try { closed = JSON.parse(localStorage.getItem('closed')) || {}; } catch { /* storage is off */ }
const isClosed = (s) => closed[idOf(s)] === stamp(s);

function setClosed(next) {
  closed = next;
  try { localStorage.setItem('closed', JSON.stringify(closed)); } catch { /* lasts until reload */ }
  render();
}

function press(target) {
  if (target.closest('#hidden')) return setClosed({});
  const id = target.closest('.close')?.dataset.id;
  if (!id) return;
  // Keep only what still hides a card.
  const next = Object.fromEntries(data.sessions.filter((s) => isClosed(s) || idOf(s) === id).map((s) => [idOf(s), stamp(s)]));
  setClosed(next);
}
// While a button is held, or a card melts away, the board is not redrawn: every button
// stays where the finger expects it, also for quick presses one after another.
let held = null;
let released = [];
let settle;
const buttonAt = (x, y) => document.elementFromPoint(x, y)?.closest('.close, #hidden');
function letGo() {
  held?.classList.remove('pressed');
  held = null;
}
document.addEventListener('pointerdown', (e) => {
  const button = e.target.closest('.close, #hidden');
  if (!button || e.button !== 0 || held || released.includes(button)) return;
  held = button;
  button.classList.add('pressed');
});
document.addEventListener('pointerup', (e) => {
  const button = held;
  if (!button) return;
  held = null;
  if (buttonAt(e.clientX, e.clientY) !== button) return button.classList.remove('pressed'); // slid off: changed their mind
  released.push(button);
  // A quick tap still shows the glass before the card goes.
  setTimeout(() => button.closest('.card')?.classList.add('leaving'), 120);
  clearTimeout(settle);
  settle = setTimeout(finishPresses, 380);
});
function finishPresses() {
  // Another button is down: it finishes them all when it is let go.
  if (held) { settle = setTimeout(finishPresses, 100); return; }
  const pressed = released;
  released = [];
  pressed.forEach(press);
  pressed.forEach((button) => button.classList.remove('pressed'));
}
document.addEventListener('pointercancel', letGo);
window.addEventListener('blur', letGo);
document.addEventListener('click', (e) => { if (e.detail === 0) press(e.target); }); // keyboard

// The pointer hides itself while nobody moves it.
let pointerTimer;
document.addEventListener('pointermove', () => {
  document.body.classList.add('pointer');
  clearTimeout(pointerTimer);
  pointerTimer = setTimeout(() => document.body.classList.remove('pointer'), 3000);
});

// Lets a name break between words only, in languages that write without spaces too.
// A particle or a mark stays with the word before it.
const segmenter = globalThis.Intl?.Segmenter && new Intl.Segmenter(lang, { granularity: 'word' });
const breakable = (name) => (segmenter
  ? [...segmenter.segment(name)].map(({ segment }, i) => (i && !/^[\p{P}\p{S}\sー\u3041-\u309f]/u.test(segment) ? '<wbr>' : '') + esc(segment)).join('')
  : esc(name));

function card(s) {
  const working = s.state === 'working';
  // big text: the chat's name when known, otherwise the folder; the folder goes in the small line
  const name = s.title || s.project;
  const source = SOURCE[s.source] || s.source;
  const where = s.title ? s.project : s.session.slice(0, 4);
  const head = working ? '' : `<div class="label"><span class="state">${esc(words.state[s.state])}</span><span class="sid"> · ${esc(where)}</span>${badge(source)}</div>`;
  // From the request to now, waits included. A finished chat's total stands still.
  const total = words.total(duration((s.state === 'done' ? s.since : serverNow()) - s.startedAt));
  // First seen when it was already done: how long it took is not known.
  const unseen = s.state === 'done' && s.since === s.startedAt;
  const time = working ? total : words.ago(duration(serverNow() - s.since));
  const aged = !working && serverNow() - s.since > FRESH_MS;
  const why = [working && s.title && s.project, whyText(s)].filter(Boolean).join(' · ');
  return `<div class="card ${s.state}${aged ? ' aged' : ''}">
    <button class="close" data-id="${esc(idOf(s))}" aria-label="${esc(words.dismiss)}: ${esc(name)}">×<span class="glass"></span></button>
    ${head}
    <div class="name"><div class="project">${breakable(name)}</div></div>
    <div class="row"><div class="detail">${working ? badge(source) : ''}${esc(why)}</div><div class="elapsed">${esc(time)}</div></div>
    <div class="row more"><div class="subs">${esc([subagentsText(s), tasksText(s)].filter(Boolean).join(' · '))}</div><div class="total">${working || unseen ? '' : esc(total)}</div></div>
  </div>`;
}

function render() {
  if (held || released.length) return;
  const all = data.sessions.filter((s) => !isClosed(s));
  const hiddenCount = data.sessions.length - all.length;
  $('hidden').hidden = hiddenCount === 0;
  $('hidden').firstElementChild.textContent = words.hidden(hiddenCount);
  // waiting first (longest wait first), then done (most recent first)
  const waiting = all.filter((s) => s.state === 'waiting').sort((a, b) => a.since - b.since);
  const done = all.filter((s) => s.state === 'done').sort((a, b) => b.since - a.since);
  const working = all.filter((s) => s.state === 'working').sort((a, b) => (a.title || a.project).localeCompare(b.title || b.project));
  // freshly stopped chats come first and the first one gets the most room; aged ones are
  // dimmed, never hidden
  const isFresh = (s) => serverNow() - s.since <= FRESH_MS;
  const ordered = [...waiting, ...done];
  const fresh = ordered.filter(isFresh);
  const stopped = [...fresh, ...ordered.filter((s) => !isFresh(s))];
  const hero = fresh.length ? stopped.splice(0, 1) : [];

  // Rows share the height by weight, so whatever is there fills the screen.
  const { clientWidth: width, clientHeight: height } = document.body;
  const lines = [
    ...deal(hero, 1).map((cards) => [6, cards]),
    ...deal(stopped, rowsFor(stopped.length, width, hero.length ? height / 3 : height * 0.7)).map((cards) => [2.6, cards]),
    ...deal(working, rowsFor(working.length, width, hero.length || stopped.length ? height / 6 : height)).map((cards) => [1.4, cards]),
  ];
  const html = lines.map(([weight, cards]) => `<div class="line" style="flex-grow:${weight}">${cards.map(card).join('')}</div>`).join('');
  document.body.classList.toggle('empty', all.length === 0);
  const drawn = `${width}x${height} ${html}`;
  if (drawn === lastDrawn) return;
  lastDrawn = drawn;
  $('cards').innerHTML = html;
  $('cards').querySelectorAll('.card').forEach(fit);
}
let lastDrawn = '';

// The number of rows that lets the text of `count` cards be largest in the space.
function rowsFor(count, width, height) {
  let best = 1;
  let bestSize = 0;
  for (let rows = 1; rows <= count; rows++) {
    const size = Math.min(height / rows, width / Math.ceil(count / rows) / 2.8);
    if (size > bestSize) [best, bestSize] = [rows, size];
  }
  return best;
}

// Splits the cards into rows of nearly equal length; the longer ones come last.
function deal(cards, rows) {
  const out = [];
  for (let row = 0; cards.length > 0 && row < rows; row++) {
    out.push(cards.slice(Math.floor(row * cards.length / rows), Math.floor((row + 1) * cards.length / rows)));
  }
  return out;
}

// Sizes a card's text to its box: the small lines by the box, then the name as large as
// the rest of the box allows, on more than one line when that makes it larger.
const nameSizes = new Map();
function fit(el) {
  const { clientWidth: w, clientHeight: h } = el;
  const small = el.classList.contains('working') ? Math.min(h * 0.17, w * 0.041) : Math.min(h * 0.115, w * 0.048);
  el.style.fontSize = `${Math.max(11, Math.min(small, 60))}px`;
  const box = el.querySelector('.name');
  const name = box.firstElementChild;
  // In a very small card the name matters most: drop the last line, then the rest.
  for (const level of ['tight', 'tiny']) {
    if (box.clientHeight >= 16) break;
    el.classList.add(level);
  }
  const key = `${name.textContent}|${box.clientWidth}|${box.clientHeight}`;
  let size = nameSizes.get(key);
  if (!size) {
    const fits = (px) => {
      name.style.fontSize = `${px}px`;
      return name.scrollWidth <= box.clientWidth && name.offsetHeight <= box.clientHeight;
    };
    let low = 12;
    let high = Math.max(low, Math.min(box.clientHeight / 1.16, w * 0.17));
    while (high - low > 1) {
      const middle = (low + high) / 2;
      if (fits(middle)) low = middle; else high = middle;
    }
    size = Math.floor(low * 0.98);
    if (nameSizes.size > 200) nameSizes.clear();
    nameSizes.set(key, size);
  }
  name.style.fontSize = `${size}px`;
  // Settle what was measured: one line stays one line, whatever the rounding.
  const over = name.scrollWidth > box.clientWidth || name.offsetHeight > box.clientHeight;
  name.classList.toggle('clip', over || name.offsetHeight < size * 1.7);
}
window.addEventListener('resize', render);

function connect() {
  const k = params.get('k');
  const es = new EventSource(k ? `/v1/stream?k=${encodeURIComponent(k)}` : '/v1/stream');
  es.onmessage = (e) => {
    const next = JSON.parse(e.data);
    // A replaced server comes with its own page: load that one.
    if (data.version && data.version !== next.version) return location.reload();
    data = next;
    offset = data.now - Date.now();
    $('conn').className = 'ok';
    $('empty').textContent = words.empty;
    render();
  };
  es.onerror = () => {
    $('conn').className = '';
    $('conn').textContent = words.disconnected;
    $('empty').textContent = words.disconnected;
  };
}

// Burn-in protection: move the whole board slightly, so nothing stays on the same pixels.
const SHIFTS = [[0, 0], [0.8, 0.4], [0.3, -0.8], [-0.7, -0.3], [-0.4, 0.8], [0.6, -0.5], [-0.8, 0.2]];
let shift = 0;
setInterval(() => {
  const [x, y] = SHIFTS[++shift % SHIFTS.length];
  document.body.style.transform = `translate(${x}vw, ${y}vh)`;
}, SHIFT_MS);

document.documentElement.lang = lang;
$('empty').textContent = words.connecting;
$('conn').textContent = words.connecting;
connect();
setInterval(render, 1000);

// Installable on this computer. Elsewhere the board is plain HTTP, where browsers have no
// service worker; there, Add to Home Screen keeps the private link by itself.
if (['127.0.0.1', 'localhost'].includes(location.hostname)) {
  document.head.append(Object.assign(document.createElement('link'), { rel: 'manifest', href: '/manifest.webmanifest' }));
  navigator.serviceWorker?.register('/sw.js').catch(() => {});
}

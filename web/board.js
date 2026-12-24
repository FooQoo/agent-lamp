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
    separator: '・',
    dismiss: '次に動くまで隠す',
    hidden: (n) => `隠した${n}件を表示`,
    empty: 'セッションはありません',
    connecting: 'サーバーに接続しています…',
    disconnected: 'サーバーに接続できません（再接続を試みています）',
  },
};
const SOURCE = { 'claude-code': 'Claude', codex: 'Codex' };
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

// "3 subagents running (Explore×2, Plan)"
function subagentsText(s) {
  const counts = new Map();
  for (const a of s.subagents) counts.set(a.type, (counts.get(a.type) || 0) + 1);
  if (!counts.size) return '';
  const kinds = [...counts].map(([type, n]) => (n > 1 ? `${type}×${n}` : type));
  return words.subagents(s.subagents.length, kinds.join(words.separator));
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
// While a button is held the board is not redrawn, so the button stays under the finger.
let held = null;
const buttonAt = (x, y) => document.elementFromPoint(x, y)?.closest('.close, #hidden');
function letGo() {
  held?.classList.remove('pressed');
  held = null;
}
document.addEventListener('pointerdown', (e) => {
  const button = e.target.closest('.close, #hidden');
  if (!button || e.button !== 0 || held) return;
  held = button;
  button.classList.add('pressed');
});
document.addEventListener('pointerup', (e) => {
  const button = held;
  if (!button || button.dataset.done) return;
  if (buttonAt(e.clientX, e.clientY) !== button) return letGo(); // slid off: changed their mind
  button.dataset.done = '1';
  // A quick tap still shows the glass before the card goes.
  setTimeout(() => button.closest('.card')?.classList.add('leaving'), 120);
  setTimeout(() => { delete button.dataset.done; letGo(); press(button); }, 380);
});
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

function card(s) {
  const working = s.state === 'working';
  // big text: the chat's name when known, otherwise the folder; the folder goes in the small line
  const name = s.title || s.project;
  const source = SOURCE[s.source] || s.source;
  const where = s.title ? s.project : s.session.slice(0, 4);
  const head = working ? '' : `<div class="label">${esc(words.state[s.state])}<span class="sid"> · ${esc(where)}</span>${badge(source)}</div>`;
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
    <div class="project">${esc(name)}</div>
    <div class="row"><div class="detail">${working ? badge(source) : ''}${esc(why)}</div><div class="elapsed">${esc(time)}</div></div>
    <div class="row more"><div class="subs">${esc(subagentsText(s))}</div><div class="total">${working || unseen ? '' : esc(total)}</div></div>
  </div>`;
}

function render() {
  if (held) return;
  const all = data.sessions.filter((s) => !isClosed(s));
  const hiddenCount = data.sessions.length - all.length;
  $('hidden').hidden = hiddenCount === 0;
  $('hidden').firstElementChild.textContent = words.hidden(hiddenCount);
  // waiting first (longest wait first), then done (most recent first)
  const waiting = all.filter((s) => s.state === 'waiting').sort((a, b) => a.since - b.since);
  const done = all.filter((s) => s.state === 'done').sort((a, b) => b.since - a.since);
  const working = all.filter((s) => s.state === 'working').sort((a, b) => (a.title || a.project).localeCompare(b.title || b.project));
  // freshly stopped chats take the big slot; aged ones move down (dimmed, never hidden)
  const isFresh = (s) => serverNow() - s.since <= FRESH_MS;
  const ordered = [...waiting, ...done];
  const stopped = [...ordered.filter(isFresh), ...ordered.filter((s) => !isFresh(s))];

  const hero = $('hero');
  hero.hidden = stopped.length === 0;
  hero.innerHTML = stopped[0] ? card(stopped[0]) : '';
  if (stopped[0]) {
    hero.firstElementChild.style.height = '100%';
    // fit long project names on one line by measuring the rendered width
    const el = hero.querySelector('.project');
    const max = Math.min(innerHeight * 0.17, innerWidth * 0.11);
    el.style.fontSize = `${max}px`;
    if (el.scrollWidth > el.clientWidth) el.style.fontSize = `${Math.floor(max * el.clientWidth / el.scrollWidth * 0.98)}px`;
  }
  $('others').innerHTML = stopped.slice(1).map(card).join('');
  $('working').innerHTML = working.map(card).join('');

  document.body.classList.toggle('empty', all.length === 0);
  document.body.classList.toggle('idle', stopped.length === 0 && working.length > 0);
}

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

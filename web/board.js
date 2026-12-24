const LABEL = { waiting: '待っています', done: '完了', working: '作業中' };
const SOURCE = { 'claude-code': 'Claude Code', codex: 'Codex' };
let data = { sessions: [] };
let offset = 0; // server clock - local clock
const params = new URLSearchParams(location.search);
// Burn-in protection: bright fill only for the first N minutes after stopping.
const FRESH_MS = Number(params.get('fresh') || 5) * 60_000;
const SHIFT_MS = 120_000;

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

const serverNow = () => Date.now() + offset;

function duration(ms) {
  const s = Math.max(0, Math.floor(ms / 1000));
  if (s < 60) return `${s}秒`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}分`;
  const h = Math.floor(m / 60);
  return `${h}時間${m % 60}分`;
}

// "サブエージェント 3 稼働中（Explore×2・Plan）"
function subsText(s) {
  const list = s.subagents || [];
  if (!list.length) return '';
  const counts = {};
  for (const a of list) counts[a.type] = (counts[a.type] || 0) + 1;
  const kinds = Object.entries(counts).map(([t, n]) => (n > 1 ? `${t}×${n}` : t)).join('・');
  return `サブエージェント ${list.length} 稼働中（${esc(kinds)}）`;
}

function card(s) {
  const src = SOURCE[s.source] || s.source;
  // big text: the chat's name when known, otherwise the folder; the folder goes in the small line
  const name = s.title || s.project;
  const where = s.title ? s.project : `${src} ${s.session.slice(0, 4)}`;
  const head = s.state === 'working' ? '' : `<div class="label">${LABEL[s.state]}<span class="sid"> · ${esc(where)}</span></div>`;
  // From the request to now, waits included. A finished chat's total stands still.
  const total = `合計 ${duration((s.state === 'done' ? s.since : serverNow()) - s.startedAt)}`;
  const working = s.state === 'working';
  const time = working ? total : `${duration(serverNow() - s.since)}前から`;
  const aged = s.state !== 'working' && serverNow() - s.since > FRESH_MS;
  return `<div class="card ${s.state}${aged ? ' aged' : ''}">
    ${head}
    <div class="project">${esc(name)}</div>
    <div class="row"><div class="detail">${s.state === 'working' && s.title ? `${esc(s.project)} · ` : ''}${esc(s.detail && s.detail !== LABEL[s.state] ? s.detail : '')}</div><div class="elapsed">${time}</div></div>
    <div class="row more"><div class="subs">${subsText(s)}</div><div class="total">${working ? '' : total}</div></div>
  </div>`;
}

function render() {
  const all = data.sessions;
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
    data = JSON.parse(e.data);
    offset = data.now - Date.now();
    $('conn').className = 'ok';
    render();
  };
  es.onerror = () => {
    $('conn').className = '';
    $('conn').textContent = 'サーバーに接続できません（再接続を試みています）';
  };
}

// Burn-in protection: move the whole board slightly, so nothing stays on the same pixels.
const SHIFTS = [[0, 0], [0.8, 0.4], [0.3, -0.8], [-0.7, -0.3], [-0.4, 0.8], [0.6, -0.5], [-0.8, 0.2]];
let shift = 0;
setInterval(() => {
  const [x, y] = SHIFTS[++shift % SHIFTS.length];
  document.body.style.transform = `translate(${x}vw, ${y}vh)`;
}, SHIFT_MS);

connect();
setInterval(render, 1000);

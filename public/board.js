const LABEL = { waiting: '待っています', done: '完了', working: '作業中' };
const SOURCE = { 'claude-code': 'Claude Code', codex: 'Codex' };
let data = { sessions: [] };
let offset = 0; // server clock - local clock

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

function elapsed(since) {
  const s = Math.max(0, Math.floor((Date.now() + offset - since) / 1000));
  if (s < 60) return `${s}秒`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}分`;
  const h = Math.floor(m / 60);
  return `${h}時間${m % 60}分`;
}

function card(s) {
  const src = SOURCE[s.source] || s.source;
  const head = s.state === 'working' ? '' : `<div class="label">${LABEL[s.state]}<span class="sid"> · ${esc(src)} ${esc(s.session.slice(0, 4))}</span></div>`;
  const time = s.state === 'working' ? elapsed(s.since) : `${elapsed(s.since)}前から`;
  return `<div class="card ${s.state}">
    ${head}
    <div class="project">${esc(s.project)}</div>
    <div class="row"><div class="detail">${esc(s.detail || LABEL[s.state])}</div><div class="elapsed">${time}</div></div>
  </div>`;
}

function render() {
  const all = data.sessions;
  // waiting first (longest wait first), then done (most recent first)
  const waiting = all.filter((s) => s.state === 'waiting').sort((a, b) => a.since - b.since);
  const done = all.filter((s) => s.state === 'done').sort((a, b) => b.since - a.since);
  const working = all.filter((s) => s.state === 'working').sort((a, b) => a.project.localeCompare(b.project));
  const stopped = [...waiting, ...done];

  const hero = $('hero');
  hero.hidden = stopped.length === 0;
  hero.innerHTML = stopped[0] ? card(stopped[0]) : '';
  if (stopped[0]) hero.firstElementChild.style.height = '100%';
  $('others').innerHTML = stopped.slice(1).map(card).join('');
  $('working').innerHTML = working.map(card).join('');

  document.body.classList.toggle('empty', all.length === 0);
  document.body.classList.toggle('idle', stopped.length === 0 && working.length > 0);
}

function connect() {
  const es = new EventSource('/v1/stream');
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

connect();
setInterval(render, 1000);

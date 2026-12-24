// agent-lamp: a localhost-only status board for coding agents.
// Agents (or their adapters) POST normalized events to /v1/events.
// The board page subscribes to /v1/stream (Server-Sent Events).
import { createServer } from 'node:http';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { randomBytes, timingSafeEqual } from 'node:crypto';
import { homedir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const HOST = '127.0.0.1';
const PORT = Number(process.env.AGENT_LAMP_PORT || 47615);
const TTL_MS = Number(process.env.AGENT_LAMP_TTL_HOURS || 6) * 3600_000;
const STATES = new Set(['working', 'waiting', 'done', 'ended']);
const MAX_BODY = 4096;
// Optional read-only board on the home network (for an iPad etc.). Writing stays localhost-only.
const LAN = process.env.AGENT_LAMP_LAN === '1';
const LAN_PORT = Number(process.env.AGENT_LAMP_LAN_PORT || 47616);
const TOKEN_FILE = join(homedir(), '.config', 'agent-lamp', 'token');
const PUBLIC = join(dirname(fileURLToPath(import.meta.url)), 'public');

/** key -> { source, session, project, state, detail, since, lastAt } */
const sessions = new Map();
const clients = new Set();

const str = (v, max) => (typeof v === 'string' && v.trim() ? v.trim().slice(0, max) : null);

const SUB_IDLE_MS = 30 * 60_000; // drop a subagent that went quiet (lost SubagentStop)

function setState(cur, state, detail, at) {
  if (cur.state !== state) Object.assign(cur, { state, detail, since: at, waitAgent: null });
  else cur.detail = detail ?? cur.detail; // same state: keep "since" and the previous detail
  cur.lastAt = at;
}

function applyEvent(raw) {
  const source = str(raw.source, 40);
  const session = str(raw.session, 120);
  const state = STATES.has(raw.state) ? raw.state : null;
  const sub = raw.subagent && typeof raw.subagent === 'object'
    ? { id: str(raw.subagent.id, 120), type: str(raw.subagent.type, 60), status: raw.subagent.status }
    : null;
  if (!source || !session || (!state && !sub?.id)) return false;
  const at = Number.isFinite(raw.at) ? raw.at : Date.now();
  const key = `${source}:${session}`;
  let cur = sessions.get(key);
  if (state === 'ended') {
    if (!cur || at >= cur.lastAt) sessions.delete(key);
    return true;
  }
  const project = str(raw.project, 80) || cur?.project || 'unknown';
  // the chat's name; adapters may send it only now and then, so keep the last known one
  const title = str(raw.title, 100) || cur?.title || null;
  const detail = str(raw.detail, 80);
  if (!cur) {
    cur = { source, session, project, title, state: state || 'working', detail, since: at, lastAt: at,
            subagents: [], subStops: {}, waitAgent: null };
    sessions.set(key, cur);
  }
  Object.assign(cur, { project, title });

  // subagent started / stopped (hooks are async: a stop may arrive before its start)
  if (sub?.id && (sub.status === 'running' || sub.status === 'stopped')) {
    cur.subagents = cur.subagents.filter((a) => a.id !== sub.id);
    if (sub.status === 'stopped') cur.subStops[sub.id] = at;
    else if (!(cur.subStops[sub.id] > at)) cur.subagents.push({ id: sub.id, type: sub.type || 'agent', since: at, lastAt: at });
    return true;
  }
  if (!state) return false;

  // an event from inside a running subagent: count it as subagent activity and leave the
  // main chat's state alone, except for permission prompts the user has to answer
  const agent = str(raw.agent, 120);
  const fromSub = agent && cur.subagents.find((a) => a.id === agent);
  if (fromSub) {
    fromSub.lastAt = at;
    if (state === 'waiting') {
      setState(cur, 'waiting', `${fromSub.type}: ${detail ?? '確認待ち'}`, at);
      cur.waitAgent = agent;
    } else if (state === 'working' && cur.state === 'waiting' && cur.waitAgent === agent) {
      setState(cur, 'working', fromSub.type, at);
    }
    return true;
  }

  if (at < cur.lastAt) return true; // out-of-order (async hooks): ignore older event
  setState(cur, state, detail, at);
  return true;
}

function prune() {
  const now = Date.now();
  let changed = false;
  for (const [k, s] of sessions) {
    const before = s.subagents.length;
    s.subagents = s.subagents.filter((a) => now - a.lastAt <= SUB_IDLE_MS);
    for (const id of Object.keys(s.subStops)) if (now - s.subStops[id] > SUB_IDLE_MS) delete s.subStops[id];
    if (s.subagents.length !== before) changed = true;
    const last = Math.max(s.lastAt, ...s.subagents.map((a) => a.lastAt));
    if (now - last > TTL_MS) {
      sessions.delete(k);
      changed = true;
    }
  }
  if (changed) broadcast();
}

function snapshot() {
  const list = [...sessions.values()].map(({ subStops, waitAgent, ...s }) => ({
    ...s,
    subagents: s.subagents.map(({ type, since }) => ({ type, since })), // ids stay on the server
  }));
  return JSON.stringify({ now: Date.now(), sessions: list });
}

function broadcast() {
  const msg = `data: ${snapshot()}\n\n`;
  for (const res of clients) res.write(msg);
}

// Only accept requests addressed to this machine (blocks DNS rebinding).
function hostOk(req) {
  const h = (req.headers.host || '').toLowerCase();
  return h === `127.0.0.1:${PORT}` || h === `localhost:${PORT}`;
}

async function serveFile(res, name, type) {
  try {
    const body = await readFile(join(PUBLIC, name));
    res.writeHead(200, { 'Content-Type': type, 'Cache-Control': 'no-store' });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
}

const server = createServer((req, res) => {
  if (!hostOk(req)) return res.writeHead(421).end();
  const url = new URL(req.url, `http://${req.headers.host}`);

  if (req.method === 'POST' && url.pathname === '/v1/events') {
    if (!(req.headers['content-type'] || '').startsWith('application/json')) {
      return res.writeHead(415).end();
    }
    let size = 0;
    const chunks = [];
    req.on('data', (c) => {
      size += c.length;
      if (size > MAX_BODY) req.destroy();
      else chunks.push(c);
    });
    req.on('end', () => {
      let ok = false;
      try {
        const body = JSON.parse(Buffer.concat(chunks).toString('utf8'));
        const list = Array.isArray(body) ? body : [body];
        ok = list.map(applyEvent).some(Boolean);
      } catch {}
      if (ok) broadcast();
      res.writeHead(ok ? 204 : 400).end();
    });
    return;
  }

  if (serveBoard(req, res, url)) return;
  res.writeHead(404).end();
});

function serveBoard(req, res, url) {
  if (req.method !== 'GET') return false;
  if (url.pathname === '/v1/stream') {
    res.writeHead(200, {
      'Content-Type': 'text/event-stream',
      'Cache-Control': 'no-store',
      Connection: 'keep-alive',
    });
    res.write(`retry: 2000\ndata: ${snapshot()}\n\n`);
    clients.add(res);
    req.on('close', () => clients.delete(res));
    return true;
  }
  if (url.pathname === '/v1/sessions') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(snapshot());
    return true;
  }
  if (url.pathname === '/') return serveFile(res, 'index.html', 'text/html; charset=utf-8'), true;
  if (url.pathname === '/board.js') return serveFile(res, 'board.js', 'text/javascript; charset=utf-8'), true;
  return false;
}

async function loadToken() {
  try {
    const t = (await readFile(TOKEN_FILE, 'utf8')).trim();
    if (t.length >= 16) return t;
  } catch {}
  const t = randomBytes(12).toString('base64url');
  await mkdir(dirname(TOKEN_FILE), { recursive: true });
  await writeFile(TOKEN_FILE, `${t}\n`, { mode: 0o600 });
  return t;
}

function tokenOk(given, token) {
  const a = Buffer.from(String(given || ''));
  const b = Buffer.from(token);
  return a.length === b.length && timingSafeEqual(a, b);
}

if (LAN) {
  const token = await loadToken();
  const lan = createServer((req, res) => {
    const url = new URL(req.url, 'http://lan');
    // board.js is static and public; the page and the data need the token
    if (url.pathname !== '/board.js' && !tokenOk(url.searchParams.get('k'), token)) return res.writeHead(403).end();
    if (url.pathname === '/v1/sessions' || !serveBoard(req, res, url)) res.writeHead(404).end();
  });
  lan.listen(LAN_PORT, '0.0.0.0', () => console.log(`agent-lamp read-only board on LAN port ${LAN_PORT}`));
}

setInterval(() => {
  for (const res of clients) res.write(': ping\n\n');
}, 15_000).unref();
setInterval(prune, 60_000).unref();

server.listen(PORT, HOST, () => {
  console.log(`agent-lamp listening on http://${HOST}:${PORT}`);
});

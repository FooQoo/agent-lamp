// agent-lamp: a localhost-only status board for coding agents.
// Agents (or their adapters) POST normalized events to /v1/events.
// The board page subscribes to /v1/stream (Server-Sent Events).
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const HOST = '127.0.0.1';
const PORT = Number(process.env.AGENT_LAMP_PORT || 47615);
const TTL_MS = Number(process.env.AGENT_LAMP_TTL_HOURS || 6) * 3600_000;
const STATES = new Set(['working', 'waiting', 'done', 'ended']);
const MAX_BODY = 4096;
const PUBLIC = join(dirname(fileURLToPath(import.meta.url)), 'public');

/** key -> { source, session, project, state, detail, since, lastAt } */
const sessions = new Map();
const clients = new Set();

const str = (v, max) => (typeof v === 'string' && v.trim() ? v.trim().slice(0, max) : null);

function applyEvent(raw) {
  const source = str(raw.source, 40);
  const session = str(raw.session, 120);
  const state = STATES.has(raw.state) ? raw.state : null;
  if (!source || !session || !state) return false;
  const at = Number.isFinite(raw.at) ? raw.at : Date.now();
  const key = `${source}:${session}`;
  const cur = sessions.get(key);
  if (cur && at < cur.lastAt) return true; // out-of-order (async hooks): ignore older event
  if (state === 'ended') {
    sessions.delete(key);
    return true;
  }
  const detail = str(raw.detail, 80);
  const project = str(raw.project, 80) || cur?.project || 'unknown';
  if (!cur || cur.state !== state) {
    sessions.set(key, { source, session, project, state, detail, since: at, lastAt: at });
  } else {
    // same state: keep "since"; keep the previous detail when the new one is empty
    Object.assign(cur, { project, detail: detail ?? cur.detail, lastAt: at });
  }
  return true;
}

function prune() {
  const now = Date.now();
  let changed = false;
  for (const [k, s] of sessions) {
    if (now - s.lastAt > TTL_MS) {
      sessions.delete(k);
      changed = true;
    }
  }
  if (changed) broadcast();
}

function snapshot() {
  return JSON.stringify({ now: Date.now(), sessions: [...sessions.values()] });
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

  if (req.method === 'GET' && url.pathname === '/v1/stream') {
    res.writeHead(200, {
      'Content-Type': 'text/event-stream',
      'Cache-Control': 'no-store',
      Connection: 'keep-alive',
    });
    res.write(`retry: 2000\ndata: ${snapshot()}\n\n`);
    clients.add(res);
    req.on('close', () => clients.delete(res));
    return;
  }

  if (req.method === 'GET' && url.pathname === '/v1/sessions') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    return res.end(snapshot());
  }

  if (req.method === 'GET' && url.pathname === '/') return serveFile(res, 'index.html', 'text/html; charset=utf-8');
  if (req.method === 'GET' && url.pathname === '/board.js') return serveFile(res, 'board.js', 'text/javascript; charset=utf-8');
  res.writeHead(404).end();
});

setInterval(() => {
  for (const res of clients) res.write(': ping\n\n');
}, 15_000).unref();
setInterval(prune, 60_000).unref();

server.listen(PORT, HOST, () => {
  console.log(`agent-lamp listening on http://${HOST}:${PORT}`);
});

// Sends fake events to the running server through the public ingress (/v1/events).
// Usage: node scripts/demo.mjs [--loop | --clear]
const URL = process.env.AGENT_LAMP_URL || 'http://127.0.0.1:47615/v1/events';
const now = Date.now();
const min = 60_000;

async function send(events) {
  const res = await fetch(URL, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(events) });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
}

const base = [
  { source: 'claude-code', session: 'demo-a111', project: 'agent-board', state: 'waiting', detail: 'Bash の許可待ち', at: now - 7 * min },
  { source: 'claude-code', session: 'demo-b222', project: 'recipe-notes', state: 'done', detail: '完了', at: now - 2 * min },
  { source: 'codex', session: 'demo-c333', project: 'weather-app', state: 'waiting', detail: '返事待ち', at: now - 1 * min },
  { source: 'claude-code', session: 'demo-d444', project: 'handbook', state: 'working', detail: 'Edit', at: now - 4 * min },
  { source: 'claude-code', session: 'demo-e555', project: 'PhotoLab', state: 'working', detail: '考え中', at: now - 30_000 },
];

if (process.argv.includes('--clear')) {
  const ids = [...base.map((e) => [e.source, e.session]), ['claude-code', 'demo-f666']];
  await send(ids.map(([source, session]) => ({ source, session, state: 'ended', at: Date.now() + 1 })));
  console.log('cleared demo sessions');
  process.exit(0);
}

await send(base);
console.log('sent demo sessions');

if (process.argv.includes('--loop')) {
  // cycle one session through working -> waiting -> done to watch transitions
  const cycle = [
    { state: 'working', detail: 'Bash' },
    { state: 'waiting', detail: 'Bash の許可待ち' },
    { state: 'working', detail: '考え中' },
    { state: 'done', detail: '完了' },
  ];
  let i = 0;
  setInterval(async () => {
    const step = cycle[i++ % cycle.length];
    await send({ source: 'claude-code', session: 'demo-f666', project: 'notebook', ...step, at: Date.now() });
    console.log('notebook ->', step.state);
  }, 5000);
}

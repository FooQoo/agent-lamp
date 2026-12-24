import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
export const binary = process.env.AGENT_LAMP_E2E_BINARY ?? path.join(repoRoot, 'target', 'debug', 'agent-lamp');

type Payload = Record<string, unknown>;
type Env = Record<string, string>;

/** A board of its own: a temporary home, two free ports, and the hooks that feed it. */
export class Lamp {
  private readonly home = mkdtempSync(path.join(os.tmpdir(), 'agent-lamp-e2e-'));

  private constructor(readonly port: number) {}

  static async start(worker: number, env: Env = {}): Promise<Lamp> {
    const lamp = new Lamp(await freePorts(worker));
    lamp.open(env);
    return lamp;
  }

  get url(): string {
    return `http://127.0.0.1:${this.port}/`;
  }

  /** The board as another device opens it, on the network port with the private link's token. */
  networkUrl(query = `k=${this.token}`): string {
    return `http://127.0.0.1:${this.port + 1}/?${query}`;
  }

  get token(): string {
    return readFileSync(path.join(this.home, 'token'), 'utf8').trim();
  }

  open(env: Env = {}): void {
    this.run(['open'], '', env);
  }

  stop(): void {
    this.run(['stop']);
  }

  /** What Claude Code or Codex does: runs the hook command with a payload on its input. */
  hook(event: string, session: string, more: Payload = {}, { agent = 'claude', env = {} }: { agent?: string; env?: Env } = {}): void {
    const payload = { hook_event_name: event, session_id: session, cwd: '/work/shop', session_title: session, ...more };
    this.run(['hook', '--agent', agent], JSON.stringify(payload), env);
  }

  /** What Antigravity does with its hooks. */
  agyHook(event: string, conversation: string, more: Payload = {}): void {
    const payload = { hookEventName: event, conversationId: conversation, workspacePaths: ['/work/shop'], ...more };
    this.run(['hook', '--agent', 'agy'], JSON.stringify(payload));
  }

  /** What Antigravity does with its status line. */
  agyStatus(state: string, conversation: string): string {
    const payload = { agent_state: state, conversation_id: conversation, conversation_title: conversation };
    return this.run(['status-line', '--agent', 'agy'], JSON.stringify(payload));
  }

  /** Several hooks at the same moment, as busy sessions run them. */
  async hooksTogether(events: [event: string, session: string, more?: Payload][]): Promise<void> {
    await Promise.all(events.map(([event, session, more]) => new Promise<void>((resolve, reject) => {
      const child = spawn(binary, ['hook', '--agent', 'claude'], { env: this.env({}), stdio: ['pipe', 'ignore', 'ignore'] });
      child.on('error', reject);
      child.on('exit', () => resolve());
      child.stdin.end(JSON.stringify({ hook_event_name: event, session_id: session, cwd: '/work/shop', session_title: session, ...more }));
    })));
  }

  remove(): void {
    this.stop();
    rmSync(this.home, { recursive: true, force: true });
  }

  private env(more: Env): NodeJS.ProcessEnv {
    return {
      PATH: process.env.PATH, HOME: this.home, TMPDIR: os.tmpdir(),
      AGENT_LAMP_HOME: this.home, AGENT_LAMP_PORT: String(this.port), AGENT_LAMP_NO_BROWSER: '1', ...more,
    };
  }

  private run(args: string[], input = '', env: Env = {}): string {
    const done = spawnSync(binary, args, { input, env: this.env(env), encoding: 'utf8' });
    if (done.status !== 0) throw new Error(`agent-lamp ${args.join(' ')}: ${done.stderr}`);
    return done.stdout;
  }
}

let handedOut = 0;

/** A port and the one after it. Each worker has a range of its own, below the system's. */
async function freePorts(worker: number): Promise<number> {
  for (let attempt = 0; attempt < 100; attempt++) {
    const port = 22_000 + (worker % 100) * 200 + (handedOut++ % 100) * 2;
    if (await isFree(port) && await isFree(port + 1)) return port;
  }
  throw new Error('no free ports');
}

function isFree(port: number): Promise<boolean> {
  return new Promise((resolve) => {
    const server = net.createServer();
    server.once('error', () => resolve(false));
    server.listen(port, '127.0.0.1', () => server.close(() => resolve(true)));
  });
}

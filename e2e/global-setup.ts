import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { binary, repoRoot } from './helpers/lamp';

// The program holds the page, so every run builds it first. AGENT_LAMP_E2E_BINARY names a
// program that is already built.
export default function globalSetup(): void {
  if (process.env.AGENT_LAMP_E2E_BINARY) {
    if (!existsSync(binary)) throw new Error(`AGENT_LAMP_E2E_BINARY: no file at ${binary}`);
    return;
  }
  const built = spawnSync('cargo', ['build'], { cwd: repoRoot, stdio: 'inherit' });
  if (built.status !== 0) throw new Error('cargo build failed');
}

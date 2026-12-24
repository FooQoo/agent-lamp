import os from 'node:os';
import path from 'node:path';
import { defineConfig, devices } from '@playwright/test';

// Every test starts its own board (see helpers/fixtures.ts), so tests run side by side.
export default defineConfig({
  testDir: './tests',
  fullyParallel: true,
  workers: Number(process.env.AGENT_LAMP_E2E_WORKERS) || Math.max(1, Math.floor(os.cpus().length / 2)),
  retries: 0,
  timeout: 30_000,
  expect: { timeout: 7_000 },
  outputDir: path.join(os.tmpdir(), 'agent-lamp-e2e-results'),
  reporter: [['list']],
  globalSetup: './global-setup.ts',
  use: { locale: 'en-US', timezoneId: 'UTC', trace: 'retain-on-failure' },
  projects: [
    { name: 'mac', use: { browserName: 'chromium', viewport: { width: 1280, height: 800 } } },
    // The board mostly hangs on an iPad, so everything also runs in Safari's engine with
    // touch. Installing as an app is only for this computer's own browser.
    { name: 'ipad', testIgnore: /app\.spec/, use: { ...devices['iPad Pro 11 landscape'], locale: 'en-US' } },
  ],
});

import os from 'node:os';
import path from 'node:path';
import { defineConfig } from '@playwright/test';

// Takes the pictures in docs/images/: `pnpm --dir e2e capture`.
export default defineConfig({
  testDir: './capture',
  fullyParallel: true,
  outputDir: path.join(os.tmpdir(), 'agent-lamp-capture'),
  reporter: [['list']],
  globalSetup: './global-setup.ts',
  use: { browserName: 'webkit', timezoneId: 'UTC', deviceScaleFactor: 2 },
});

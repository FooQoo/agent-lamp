import { type Locator, type Page, test as base } from '@playwright/test';
import { Lamp } from './lamp';

// Every spec imports `test` and `expect` from here instead of from @playwright/test.
export * from '@playwright/test';

interface Options {
  /** Whether the board is also shown on the network. */
  network: boolean;
}

/** Each test gets a running board without cards, and a page that has not opened it yet. */
export const test = base.extend<Options & { lamp: Lamp; noPageErrors: void }>({
  network: [false, { option: true }],
  lamp: async ({ network }, use, info) => {
    const lamp = await Lamp.start(info.parallelIndex, { AGENT_LAMP_LAN: network ? '1' : '0' });
    await use(lamp);
    lamp.remove();
  },
  noPageErrors: [
    async ({ page }, use) => {
      const errors: Error[] = [];
      page.on('pageerror', (error) => errors.push(error));
      await use();
      base.expect(errors).toEqual([]);
    },
    { auto: true },
  ],
});

export const cards = (page: Page): Locator => page.locator('.card');
export const card = (page: Page, name: string): Locator =>
  cards(page).filter({ has: page.locator('.project', { hasText: name }) });
export const closeButton = (page: Page, name: string): Locator => page.getByRole('button', { name: `Hide until something changes: ${name}` });
/** Whichever place on the page says that the connection is gone. */
export const disconnected = (page: Page): Locator => page.getByText('Cannot reach the board. Trying again…').filter({ visible: true });

/** Where something is on the page. A card that is being drawn again has no place for a moment. */
export async function place(target: Locator) {
  let box: Awaited<ReturnType<Locator['boundingBox']>> = null;
  await base.expect.poll(async () => (box = await target.boundingBox())).not.toBeNull();
  return box!;
}

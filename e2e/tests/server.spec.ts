import { card, disconnected, expect, test } from '../helpers/fixtures';

test('the page says when the board stops, and connects again by itself', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  await expect(page.getByText('No sessions')).toBeVisible();
  lamp.stop();
  await expect(disconnected(page)).toBeVisible();
  // Hooks leave a board alone that the user stopped.
  lamp.hook('Stop', 'Pay');
  lamp.open();
  lamp.hook('Stop', 'Pay');
  await expect(card(page, 'Pay')).toBeVisible();
});

test('changing the plugin option replaces the server under an open page', async ({ page, lamp }) => {
  lamp.hook('Stop', 'Pay');
  await page.goto(lamp.url);
  await expect(card(page, 'Pay')).toBeVisible();
  lamp.hook('SessionStart', 'New', {}, { env: { CLAUDE_PLUGIN_OPTION_LAN_BOARD: 'true' } });
  lamp.hook('Stop', 'Search');
  await expect(card(page, 'Search')).toBeVisible();
  await expect(card(page, 'Pay')).toBeVisible();
  expect((await page.request.get(lamp.networkUrl())).status()).toBe(200);
});

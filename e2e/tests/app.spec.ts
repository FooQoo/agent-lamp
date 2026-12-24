import { card, disconnected, expect, test } from '../helpers/fixtures';

test('the installed app opens while the board is stopped and then connects', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  await expect(page.locator('link[rel=manifest]')).toHaveCount(1);
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  lamp.hook('Stop', 'Pay');
  await expect(card(page, 'Pay')).toBeVisible();
  lamp.stop();
  await expect(disconnected(page)).toBeVisible();
  await page.reload();
  await expect(disconnected(page)).toBeVisible();
  // The page is kept, the cards are not.
  await expect(card(page, 'Pay')).toHaveCount(0);
  lamp.open();
  lamp.hook('Stop', 'Search');
  await expect(card(page, 'Search')).toBeVisible();
});

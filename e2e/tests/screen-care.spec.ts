import { card, expect, test } from '../helpers/fixtures';

const minutes = (n: number) => n * 60_000;
const background = (element: Element) => getComputedStyle(element).backgroundColor;

test('a bright card turns dark after five minutes and stays', async ({ page, lamp }) => {
  await page.clock.install();
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash' });
  await page.goto(lamp.url);
  const pay = card(page, 'Pay');
  await expect(pay).not.toHaveClass(/aged/);
  const bright = await pay.evaluate(background);
  await page.clock.runFor(minutes(6));
  await expect(pay).toHaveClass(/aged/);
  await expect(pay).toContainText('6m ago');
  expect(await pay.evaluate(background)).not.toBe(bright);
});

test('the board moves a little every two minutes and stays on the screen', async ({ page, lamp }) => {
  await page.clock.install();
  await page.goto(lamp.url);
  const places = new Set<string>();
  for (let i = 0; i < 4; i++) {
    await page.clock.runFor(minutes(2));
    places.add(await page.evaluate(() => document.body.style.transform));
  }
  expect(places.size).toBe(4);
  for (const place of places) {
    for (const [, shift] of place.matchAll(/(-?[\d.]+)v[wh]/g)) expect(Math.abs(Number(shift))).toBeLessThanOrEqual(1);
  }
});

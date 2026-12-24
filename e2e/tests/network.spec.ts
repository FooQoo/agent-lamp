import { card, expect, test } from '../helpers/fixtures';

test.use({ network: true });

test('the pairing page leads another device to the live board', async ({ page, lamp }) => {
  await page.goto(`${lamp.url}pair`);
  await expect(page.locator('svg')).toBeVisible();
  const link = new URL((await page.locator('code').last().textContent())!);
  expect(link.searchParams.get('k')).toBe(lamp.token);
  // The link names this computer on the network; here the same port answers on localhost.
  await page.goto(lamp.networkUrl(link.searchParams.toString()));
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash' });
  await expect(card(page, 'Pay')).toContainText('Allow Bash?');
  lamp.hook('Stop', 'Pay');
  await expect(card(page, 'Pay')).toHaveClass(/done/);
});

test('without the private link there is nothing to see', async ({ page, lamp }) => {
  for (const query of ['', 'k=wrong']) {
    const response = await page.goto(lamp.networkUrl(query));
    expect(response!.status()).toBe(403);
    await expect(page.locator('#cards')).toHaveCount(0);
  }
});

test('another device can only look', async ({ page, lamp }) => {
  await page.goto(lamp.networkUrl());
  const statuses = await page.evaluate(async (k) => {
    const send = (path: string) => fetch(`${path}?k=${k}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '[]' });
    const look = (path: string) => fetch(`${path}?k=${k}`);
    return [await send('/v1/events'), await send('/v1/shutdown'), await look('/pair'), await look('/v1/sessions')].map((r) => r.status);
  }, lamp.token);
  expect(statuses).toEqual([404, 404, 404, 404]);
});

test.describe('while the network board is off', () => {
  test.use({ network: false });
  test('the pairing page says how to turn it on and shows no link', async ({ page, lamp }) => {
    await page.goto(`${lamp.url}pair`);
    await expect(page.getByRole('heading')).toContainText('off');
    expect(await page.content()).not.toContain(lamp.token);
    await expect(page.request.get(lamp.networkUrl())).rejects.toThrow();
  });
});

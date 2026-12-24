import { card, cards, closeButton, expect, test } from '../helpers/fixtures';

test.beforeEach(async ({ page, lamp }) => {
  lamp.hook('Stop', 'Pay');
  lamp.hook('Stop', 'Search');
  await page.goto(lamp.url);
  await expect(cards(page)).toHaveCount(2);
});

test('a closed card stays away over a reload, and comes back when the chat moves', async ({ page, lamp }) => {
  await closeButton(page, 'Pay').click();
  await expect(card(page, 'Pay')).toHaveCount(0);
  await expect(card(page, 'Search')).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Show 1 hidden' })).toBeVisible();
  await expect(card(page, 'Pay')).toHaveCount(0);
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash' });
  await expect(card(page, 'Pay')).toHaveClass(/waiting/);
});

test('closing is for this device only', async ({ page, lamp, browser }) => {
  await closeButton(page, 'Pay').click();
  await expect(cards(page)).toHaveCount(1);
  const other = await browser.newContext();
  const second = await other.newPage();
  await second.goto(lamp.url);
  await expect(cards(second)).toHaveCount(2);
  await other.close();
});

test('hidden cards can be shown again', async ({ page }) => {
  await closeButton(page, 'Pay').click();
  await closeButton(page, 'Search').click();
  await expect(cards(page)).toHaveCount(0);
  await page.getByRole('button', { name: 'Show 2 hidden' }).click();
  await expect(cards(page)).toHaveCount(2);
});

test('two quick presses close two cards', async ({ page }) => {
  const [first, second] = await Promise.all(['Pay', 'Search'].map(async (name) => (await closeButton(page, name).boundingBox())!));
  for (const box of [first, second]) await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await expect(page.getByRole('button', { name: 'Show 2 hidden' })).toBeVisible();
});

test('sliding off the button before letting go changes nothing', async ({ page, lamp }) => {
  const button = closeButton(page, 'Pay');
  const box = (await button.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await expect(button).toHaveClass(/pressed/);
  await page.mouse.move(box.x + 400, box.y + 200);
  await page.mouse.up();
  await expect(button).not.toHaveClass(/pressed/);
  // The board goes on after the press: news still arrives, and the card is still there.
  lamp.hook('Stop', 'Notes');
  await expect(cards(page)).toHaveCount(3);
});

test('the button is large enough for a finger', async ({ page }) => {
  const box = (await closeButton(page, 'Pay').boundingBox())!;
  expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
});

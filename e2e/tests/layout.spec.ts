import type { Page } from '@playwright/test';
import type { Lamp } from '../helpers/lamp';
import { cards, expect, test } from '../helpers/fixtures';

const screens = { landscape: [1180, 820], portrait: [820, 1180], phone: [390, 844] } as const;
const names = [
  'Pay', 'PadNoise アプリモック作成と画面仕様の見直し', 'Make the search results page faster on slow phones', 'つづきメモの全体設計',
  'Release notes', 'スケジュールの共有', 'Internationalization', 'PhotoLab', 'Paper Planet', '記事の下書き', 'API', 'テストの追加',
];

/** `count` chats: one that waits, a few that are done, the rest at work. */
function fill(lamp: Lamp, count: number, { stopped }: { stopped: boolean }): void {
  for (const [i, name] of names.slice(0, count).entries()) {
    const event = !stopped ? 'UserPromptSubmit' : i === 0 ? 'PermissionRequest' : i % 3 === 1 ? 'Stop' : 'UserPromptSubmit';
    lamp.hook(event, name, { tool_name: 'Bash' });
  }
}

/** What is wrong with the picture: unused space, or text that does not fit its card. */
function problems(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const found: string[] = [];
    const boxes = [...document.querySelectorAll('.card')].map((c) => c.getBoundingClientRect());
    const covered = boxes.reduce((sum, b) => sum + b.width * b.height, 0) / (innerWidth * innerHeight);
    if (covered < 0.85) found.push(`cards cover only ${Math.round(covered * 100)}%`);
    if (boxes.some((b) => b.left < 0 || b.top < 0 || b.right > innerWidth || b.bottom > innerHeight)) found.push('a card leaves the screen');
    for (const card of document.querySelectorAll('.card')) {
      const name = card.querySelector('.project') as HTMLElement;
      const box = card.querySelector('.name') as HTMLElement;
      const over = name.scrollWidth > box.clientWidth + 1 || name.offsetHeight > box.clientHeight + 1;
      // A name too long even at the smallest size ends in an ellipsis; that is for tiny cards only.
      const shortened = name.classList.contains('clip') && name.scrollWidth > name.clientWidth;
      if (shortened && box.clientWidth > 200) found.push(`shortened: ${name.textContent}`);
      if (over && !shortened) found.push(`cut: ${name.textContent}`);
      if (card.scrollHeight > card.clientHeight + 1) found.push(`overflows: ${name.textContent}`);
    }
    return found;
  });
}

for (const [screen, [width, height]] of Object.entries(screens)) {
  for (const count of [1, 2, 5, 12]) {
    for (const stopped of [false, true]) {
      test(`${count} ${stopped ? 'mixed' : 'working'} cards fill the ${screen} screen`, async ({ page, lamp }) => {
        fill(lamp, count, { stopped });
        await page.setViewportSize({ width, height });
        await page.goto(lamp.url);
        await expect(cards(page)).toHaveCount(count);
        await expect.poll(() => problems(page)).toEqual([]);
      });
    }
  }
}

test('the cards follow when the screen is turned', async ({ page, lamp }) => {
  fill(lamp, 5, { stopped: true });
  await page.setViewportSize({ width: 1180, height: 820 });
  await page.goto(lamp.url);
  await expect.poll(() => problems(page)).toEqual([]);
  await page.setViewportSize({ width: 820, height: 1180 });
  await expect.poll(() => problems(page)).toEqual([]);
});

test('the chat that waits is the largest', async ({ page, lamp }) => {
  fill(lamp, 5, { stopped: true });
  await page.goto(lamp.url);
  await expect(cards(page)).toHaveCount(5);
  const areas = await cards(page).evaluateAll((all) => all.map((c) => ({ area: c.clientWidth * c.clientHeight, waits: c.classList.contains('waiting') })));
  const largest = areas.sort((a, b) => b.area - a.area)[0];
  expect(largest.waits).toBe(true);
});

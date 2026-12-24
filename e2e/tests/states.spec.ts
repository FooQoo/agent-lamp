import { card, cards, expect, test } from '../helpers/fixtures';

test('a chat works, waits, goes on, finishes, and leaves while the page is open', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  await expect(page.getByText('No sessions')).toBeVisible();
  const pay = card(page, 'Pay');

  await test.step('works', async () => {
    lamp.hook('UserPromptSubmit', 'Pay', { prompt: 'SECRET' });
    await expect(pay).toHaveClass(/working/);
    await expect(pay).toContainText('Thinking');
    lamp.hook('PreToolUse', 'Pay', { tool_name: 'Bash', tool_input: { command: 'SECRET' } });
    await expect(pay).toContainText('shop · Bash');
  });
  await test.step('waits', async () => {
    lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash', tool_input: { command: 'SECRET' } });
    await expect(pay).toHaveClass(/waiting/);
    await expect(pay).toContainText('Waiting for you');
    await expect(pay).toContainText('Allow Bash?');
  });
  await test.step('goes on, then finishes', async () => {
    lamp.hook('PostToolUse', 'Pay', { tool_name: 'Bash' });
    await expect(pay).toHaveClass(/working/);
    lamp.hook('Stop', 'Pay', { last_assistant_message: 'SECRET' });
    await expect(pay).toHaveClass(/done/);
    await expect(pay).toContainText('Total');
  });
  expect(await page.content()).not.toContain('SECRET');
  lamp.hook('SessionEnd', 'Pay');
  await expect(page.getByText('No sessions')).toBeVisible();
});

for (const [agent, ask, mark] of [['claude', 'AskUserQuestion', 'Claude'], ['codex', 'request_user_input', 'Codex']]) {
  test(`a ${mark} card says the same as any other`, async ({ page, lamp }) => {
    await page.goto(lamp.url);
    const at = (event: string, more = {}) => lamp.hook(event, 'one', { cwd: '/work/pay', session_title: undefined, ...more }, { agent });
    const pay = card(page, 'pay');
    at('PreToolUse', { tool_name: 'Bash' });
    await expect(pay).toContainText('Bash');
    at('PermissionRequest', { tool_name: 'Bash' });
    await expect(pay).toContainText('Allow Bash?');
    at('PreToolUse', { tool_name: ask });
    await expect(pay).toContainText('Needs your reply');
    at('Interrupt');
    await expect(pay).toContainText('Interrupted');
    // The mark shows once there is another tool on the board.
    await expect(page.locator('.source')).toHaveCount(0);
    lamp.hook('Stop', 'two', { cwd: '/work/other', session_title: undefined }, { agent: agent === 'codex' ? 'claude' : 'codex' });
    await expect(pay.locator('.source')).toHaveText(mark);
  });
}

test('another program can put its cards beside those of Claude Code', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash' });
  await expect(card(page, 'Pay')).toBeVisible();
  await expect(page.locator('.source')).toHaveCount(0);
  const event = { source: 'my-agent', session: '42', project: 'shop', title: 'Search', state: 'waiting', reason: 'reply' };
  expect((await page.request.post(`${lamp.url}v1/events`, { data: event })).status()).toBe(204);
  await expect(card(page, 'Search')).toContainText('Needs your reply');
  await expect(card(page, 'Search').locator('.source')).toHaveText('my-agent');
  await expect(card(page, 'Pay').locator('.source')).toHaveText('Claude');
});

test('subagents are counted, and one that asks turns the card yellow until it is answered', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  lamp.hook('UserPromptSubmit', 'Pay');
  for (const [agent_id, agent_type] of [['a', 'Explore'], ['b', 'Explore'], ['c', 'Plan']]) {
    lamp.hook('SubagentStart', 'Pay', { agent_id, agent_type });
  }
  const pay = card(page, 'Pay');
  await expect(pay).toContainText('3 subagents running (Explore×2, Plan)');
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Write', agent_id: 'c', agent_type: 'Plan' });
  await expect(pay).toHaveClass(/waiting/);
  await expect(pay).toContainText('Plan: Allow Write?');
  lamp.hook('PostToolUse', 'Pay', { tool_name: 'Write', agent_id: 'c', agent_type: 'Plan' });
  await expect(pay).toHaveClass(/working/);
  lamp.hook('SubagentStop', 'Pay', { agent_id: 'c', agent_type: 'Plan' });
  await expect(pay).toContainText('2 subagents running (Explore×2)');
});

test('hooks that run at the same moment all reach the page', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  await lamp.hooksTogether(Array.from({ length: 8 }, (_, i) => ['UserPromptSubmit', `Chat ${i}`]));
  await expect(cards(page)).toHaveCount(8);
});

test.describe('on a Japanese device', () => {
  test.use({ locale: 'ja-JP' });
  test('the same board speaks Japanese', async ({ page, lamp }) => {
    lamp.hook('PermissionRequest', '決済画面の修正', { tool_name: 'Bash' });
    await page.goto(lamp.url);
    await expect(card(page, '決済画面の修正')).toContainText('待っています');
    await expect(card(page, '決済画面の修正')).toContainText('Bash の許可待ち');
    await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
  });
});

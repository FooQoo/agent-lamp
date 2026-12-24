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

test('chats of three tools share the board, each with its mark', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  lamp.hook('PermissionRequest', 'Pay', { tool_name: 'Bash' });
  // Codex and Antigravity name their chats in files, which this board's home does not have.
  lamp.hook('PermissionRequest', 'Search', { tool_name: 'apply_patch' }, { agent: 'codex' });
  lamp.agyHook('PreToolUse', 'Notes', { toolCall: { name: 'run_command' } });
  lamp.agyStatus('tool_use', 'Notes');
  await expect(cards(page)).toHaveCount(3);
  await expect(card(page, 'Pay').locator('.source')).toHaveText('Claude');
  await expect(card(page, 'Search').locator('.source')).toHaveText('Codex');
  await expect(card(page, 'Notes').locator('.source')).toHaveText('Agy');
  await expect(card(page, 'Notes')).toContainText('Allow run_command?');
});

test('a cancelled Antigravity turn does not stay yellow', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  lamp.agyHook('PreToolUse', 'Notes', { toolCall: { name: 'run_command' } });
  lamp.agyStatus('working', 'Notes');
  lamp.agyStatus('tool_use', 'Notes');
  await expect(card(page, 'Notes')).toHaveClass(/waiting/);
  lamp.agyStatus('idle', 'Notes');
  await expect(card(page, 'Notes')).toHaveClass(/done/);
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

test('a finished chat shows what still runs in the background, and never the command', async ({ page, lamp }) => {
  await page.goto(lamp.url);
  const pay = card(page, 'Pay');
  lamp.hook('UserPromptSubmit', 'Pay');
  lamp.hook('PostToolUse', 'Pay', { tool_name: 'Bash', tool_input: { command: 'SECRET' }, tool_response: { backgroundTaskId: 'b1' } });
  await expect(pay).toContainText('1 background task (shell)');
  const shell = { type: 'shell', status: 'running', command: 'SECRET', description: 'SECRET' };
  lamp.hook('Stop', 'Pay', { background_tasks: [{ id: 'b1', ...shell }, { id: 'b2', ...shell }] });
  await expect(pay).toHaveClass(/done/);
  await expect(pay).toContainText('2 background tasks (shell×2)');
  expect(await page.content()).not.toContain('SECRET');
  lamp.hook('Stop', 'Pay', { background_tasks: [] });
  await expect(pay).not.toContainText('background');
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

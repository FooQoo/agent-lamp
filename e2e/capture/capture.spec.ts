import { mkdirSync } from 'node:fs';
import path from 'node:path';
import { cards, expect, test } from '../helpers/fixtures';
import { repoRoot } from '../helpers/lamp';
import { type Chat, type Lang, scenes } from './scenes';

const minute = 60_000;

/** The events that leave a chat in its state, with the times it should show. */
function events(chat: Chat, lang: Lang, index: number): object[] {
  const now = Date.now() - 5_000;
  const base = { source: chat.codex ? 'codex' : 'claude-code', session: `s${index}`, project: chat.project, title: chat.title[lang] };
  const began = { ...base, state: 'working', reason: 'thinking', at: now - chat.began * minute };
  const { state, reason, detail } = chat;
  const at = now - (chat.since ?? chat.began) * minute;
  const subagents = (chat.subagents ?? []).map((type, i) => ({ ...base, subagent: { id: `a${i}`, type, status: 'running' }, at: now }));
  return [began, { ...base, state, reason, detail, at }, ...subagents];
}

for (const lang of ['ja', 'en'] as const) {
  const folder = path.join(repoRoot, 'docs', 'images', lang);
  for (const { name, screen: [width, height], chats } of scenes) {
    test(`${lang}/${name}`, async ({ page, lamp }) => {
      mkdirSync(folder, { recursive: true });
      const posted = await page.request.post(`${lamp.url}v1/events`, { data: chats.flatMap((chat, i) => events(chat, lang, i)) });
      expect(posted.status()).toBe(204);
      await page.setViewportSize({ width, height });
      await page.goto(`${lamp.url}?lang=${lang}`);
      await expect(cards(page)).toHaveCount(chats.length);
      await page.screenshot({ path: path.join(folder, `${name}.png`) });

      if (name !== 'mixed' && name !== 'phone') return;
      // The same picture on a device, with a transparent background, for the top of an article.
      const picture = (await page.screenshot()).toString('base64');
      const [bezel, outer, inner] = name === 'phone' ? [12, 58, 46] : [26, 46, 20];
      await page.setViewportSize({ width: width + bezel * 2 + 80, height: height + bezel * 2 + 80 });
      await page.setContent(`<style>html,body{margin:0;background:transparent}
        div{margin:40px;width:${width}px;padding:${bezel}px;border-radius:${outer}px;background:#111318;box-shadow:0 0 0 2px #3a3d45,0 18px 34px rgba(0,0,0,.35)}
        img{display:block;width:${width}px;height:${height}px;border-radius:${inner}px}</style><div><img src="data:image/png;base64,${picture}"></div>`);
      await page.screenshot({ path: path.join(folder, `${name}-device.png`), omitBackground: true });
    });
  }
}

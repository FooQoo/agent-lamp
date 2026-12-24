// Both languages hold the same pages, and the sidebar names every one of them.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { chapters } from '../.vitepress/pages.ts';

const docs = new URL('../', import.meta.url);
const pages = (folder) => readdirSync(new URL(folder, docs)).filter((f) => f.endsWith('.md')).sort();
const images = (file) => [...readFileSync(new URL(file, docs), 'utf8').matchAll(/images\/(en|ja)\/([\w-]+\.png)/g)];

for (const chapter of Object.keys(chapters)) {
  test(`${chapter}: English, Japanese, and the sidebar agree`, () => {
    const listed = chapters[chapter].flatMap((g) => g.pages.map((p) => `${p.file}.md`)).sort();
    assert.deepEqual(pages(`${chapter}/`), listed);
    assert.deepEqual(pages(`ja/${chapter}/`), listed);
  });

  test(`${chapter}: pages show the pictures of their own language`, () => {
    for (const page of pages(`${chapter}/`)) {
      const [en, ja] = [images(`${chapter}/${page}`), images(`ja/${chapter}/${page}`)];
      assert.ok(en.every((m) => m[1] === 'en') && ja.every((m) => m[1] === 'ja'), page);
      assert.deepEqual(en.map((m) => m[2]), ja.map((m) => m[2]), page);
      for (const [path] of [...en, ...ja]) assert.ok(existsSync(new URL(path, docs)), path);
    }
  });
}

test('the home page has the same parts in both languages', () => {
  const shape = (file) => [...readFileSync(new URL(file, docs), 'utf8').matchAll(/^ +(?:- )?(?:\{ )?\w+:|\b(?:title|details|text|glow|link):/gm)].map((m) => m[0]);
  assert.ok(shape('index.md').length > 10);
  assert.deepEqual(shape('index.md'), shape('ja/index.md'));
});

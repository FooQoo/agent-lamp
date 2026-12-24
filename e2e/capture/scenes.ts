export type Lang = 'ja' | 'en';

/** An invented chat. Times are minutes ago: when it stopped, and when the work began. */
export interface Chat {
  title: Record<Lang, string>;
  project: string;
  state: 'waiting' | 'done' | 'working';
  reason?: 'permission' | 'reply' | 'tool' | 'thinking' | 'interrupted';
  detail?: string;
  since?: number;
  began: number;
  codex?: boolean;
  subagents?: string[];
}

const checkout: Chat = { title: { ja: '決済画面の修正', en: 'Fix the checkout page' }, project: 'shop', state: 'waiting', reason: 'permission', detail: 'Bash', since: 1, began: 26 };
const article: Chat = { title: { ja: '記事の下書き', en: 'Draft the article' }, project: 'blog', state: 'done', since: 3, began: 41 };
const search: Chat = { title: { ja: '検索を速くする', en: 'Make search faster' }, project: 'api', state: 'waiting', reason: 'reply', since: 9, began: 34 };
const tests: Chat = { title: { ja: 'テストの追加', en: 'Add missing tests' }, project: 'app', state: 'working', reason: 'tool', detail: 'Edit', began: 12, subagents: ['Explore', 'Explore', 'Plan'] };
const images: Chat = { title: { ja: '画像の圧縮', en: 'Shrink the images' }, project: 'site', state: 'working', reason: 'tool', detail: 'Bash', began: 5 };
const upgrade: Chat = { title: { ja: 'ライブラリの更新', en: 'Upgrade libraries' }, project: 'app', state: 'working', reason: 'thinking', began: 18 };
const login: Chat = { title: { ja: 'ログインの不具合', en: 'Login bug' }, project: 'shop', state: 'done', since: 14, began: 52 };
const release: Chat = { title: { ja: 'リリースノート', en: 'Release notes' }, project: 'app', state: 'done', since: 22, began: 30 };
const work = (ja: string, en: string, project: string, detail: string, began: number): Chat => ({ title: { ja, en }, project, state: 'working', reason: 'tool', detail, began });

const screens = { ipad: [1194, 834], portrait: [834, 1194], phone: [393, 852] } as const;

export interface Scene {
  name: string;
  screen: readonly [number, number];
  chats: Chat[];
}

// Green and blue lead; only `waiting` is about yellow. A chat that waited longer ago is
// dimmed, so it stays in the picture without taking it over.
const fresh = (chat: Chat, since: number): Chat => ({ ...chat, since });
const mixed = [fresh(article, 1), fresh(release, 4), search, tests, images, upgrade];

export const scenes: Scene[] = [
  { name: 'waiting', screen: screens.ipad, chats: [checkout] },
  { name: 'done', screen: screens.ipad, chats: [article] },
  { name: 'working', screen: screens.ipad, chats: [tests, images, upgrade] },
  { name: 'mixed', screen: screens.ipad, chats: mixed },
  { name: 'dimmed', screen: screens.ipad, chats: [login, search, tests, images] },
  { name: 'two-tools', screen: screens.ipad, chats: [{ ...fresh(article, 1), codex: true }, fresh(login, 4), tests, { ...images, codex: true }, upgrade] },
  {
    name: 'many', screen: screens.ipad,
    chats: [fresh(article, 1), fresh(release, 3), fresh(login, 4), search, tests, images, upgrade,
      work('翻訳の追加', 'Add translations', 'site', 'Write', 7), work('地図の表示', 'Show the map', 'app', 'Read', 3), work('通知の設定', 'Notification settings', 'app', 'Grep', 9),
      work('検索の並び順', 'Sort the results', 'api', 'Edit', 15), work('配色の見直し', 'Review the colors', 'site', 'Read', 6)],
  },
  { name: 'portrait', screen: screens.portrait, chats: mixed },
  { name: 'phone', screen: screens.phone, chats: [fresh(article, 1), fresh(release, 4), tests, images, upgrade] },
];

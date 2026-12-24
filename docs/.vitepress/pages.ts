export type Lang = 'en' | 'ja'
interface Group extends Record<Lang, string> {
  pages: ({ file: string } & Record<Lang, string>)[]
}

// The sidebar of both languages. Every page here has a file in docs/ and in docs/ja/.
export const chapters: Record<'guide' | 'dev', Group[]> = {
  guide: [
    {
      en: 'Get started',
      ja: 'はじめに',
      pages: [
        { file: 'index', en: 'What is Agent Lamp?', ja: 'Agent Lampとは' },
        { file: 'getting-started', en: 'Install and start', ja: 'インストールと起動' },
      ],
    },
    {
      en: 'Use the board',
      ja: 'ボードを使う',
      pages: [
        { file: 'board', en: 'Reading the board', ja: 'ボードの見方' },
        { file: 'devices', en: 'iPad, phone, and app', ja: 'iPad・スマートフォン・アプリ' },
        { file: 'tools', en: 'Claude Code and Codex', ja: 'Claude CodeとCodex' },
      ],
    },
    {
      en: 'Reference',
      ja: 'リファレンス',
      pages: [
        { file: 'settings', en: 'Commands and settings', ja: 'コマンドと設定' },
        { file: 'privacy', en: 'Privacy and safety', ja: 'プライバシーと安全' },
        { file: 'troubleshooting', en: 'Troubleshooting', ja: '困ったとき' },
      ],
    },
  ],
  dev: [
    {
      en: 'Get started',
      ja: 'はじめる',
      pages: [
        { file: 'index', en: 'Set up and test', ja: '開発環境とテスト' },
        { file: 'architecture', en: 'How it works', ja: '仕組み' },
      ],
    },
    {
      en: 'Extend',
      ja: '広げる',
      pages: [
        { file: 'events', en: 'Send events', ja: 'イベントを送る' },
        { file: 'add-an-agent', en: 'Add an agent', ja: 'エージェントを足す' },
        { file: 'packaging', en: 'Package a release', ja: 'リリースの梱包' },
      ],
    },
  ],
}

export function sidebar(lang: Lang, chapter: 'guide' | 'dev') {
  const prefix = lang === 'ja' ? '/ja' : ''
  return chapters[chapter].map((group) => ({
    text: group[lang],
    items: group.pages.map((page) => ({
      text: page[lang],
      link: `${prefix}/${chapter}/${page.file === 'index' ? '' : page.file}`,
    })),
  }))
}

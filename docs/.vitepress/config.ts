import { defineConfig } from 'vitepress'
import { withMermaid } from 'vitepress-plugin-mermaid'
import { sidebar } from './pages'

// The site is served from /<repository name>/ on GitHub Pages.
const base = '/agent-lamp/'

// Runs before the page is drawn: the first page opens in the reader's language. A language
// chosen in the menu wins (theme/Layout.vue keeps it), and a link to /ja/ stays what it is.
const openInReadersLanguage = `(() => {
  if (location.pathname !== '${base}') return
  let lang
  try { lang = localStorage.getItem('agent-lamp-lang') } catch {}
  lang ||= (navigator.languages || [navigator.language]).map((l) => l.slice(0, 2)).find((l) => l === 'ja' || l === 'en')
  if (lang === 'ja') location.replace('${base}ja/' + location.search + location.hash)
})()`

export default withMermaid(
  defineConfig({
    title: 'Agent Lamp',
    base,
    cleanUrls: true,
    srcExclude: ['test/**'],
    head: [
      ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}logo.svg` }],
      ['script', {}, openInReadersLanguage],
    ],
    mermaid: { flowchart: { useMaxWidth: false } },
    vite: { optimizeDeps: { include: ['mermaid'] } },

    locales: {
      root: {
        label: 'English',
        lang: 'en',
        description: 'A board you can read from across the room: which coding agent sessions work, wait for you, or are done.',
        themeConfig: {
          nav: [
            { text: 'Guide', link: '/guide/', activeMatch: '^/guide/' },
            { text: 'Developers', link: '/dev/', activeMatch: '^/dev/' },
          ],
          sidebar: { '/guide/': sidebar('en', 'guide'), '/dev/': sidebar('en', 'dev') },
        },
      },
      ja: {
        label: '日本語',
        lang: 'ja',
        link: '/ja/',
        description: '離れたところから読めるボード。コーディングエージェントのどのセッションが作業中で、待っていて、終わったかが分かります。',
        themeConfig: {
          nav: [
            { text: 'ガイド', link: '/ja/guide/', activeMatch: '^/ja/guide/' },
            { text: '開発者向け', link: '/ja/dev/', activeMatch: '^/ja/dev/' },
          ],
          sidebar: { '/ja/guide/': sidebar('ja', 'guide'), '/ja/dev/': sidebar('ja', 'dev') },
          outline: { label: 'このページの内容' },
          docFooter: { prev: '前のページ', next: '次のページ' },
          darkModeSwitchLabel: '外観',
          lightModeSwitchTitle: 'ライトモードに切り替え',
          darkModeSwitchTitle: 'ダークモードに切り替え',
          sidebarMenuLabel: 'メニュー',
          returnToTopLabel: 'ページの先頭へ',
          langMenuLabel: '言語を変更',
          skipToContentLabel: '本文へ移動',
        },
      },
    },

    themeConfig: {
      logo: '/logo.svg',
      // VitePress shows it on pages without a sidebar: the home page.
      footer: { copyright: '© 2026 FooQoo' },
      socialLinks: [{ icon: 'github', link: 'https://github.com/fooqoo/agent-lamp' }],
      search: {
        provider: 'local',
        options: {
          locales: {
            ja: {
              translations: {
                button: { buttonText: '検索', buttonAriaLabel: '検索' },
                modal: {
                  displayDetails: '詳細を表示',
                  resetButtonTitle: '検索条件をクリア',
                  backButtonTitle: '検索を閉じる',
                  noResultsText: '一致する結果がありません',
                  footer: { selectText: '選択', navigateText: '移動', closeText: '閉じる' },
                },
              },
            },
          },
        },
      },
    },
  }),
)

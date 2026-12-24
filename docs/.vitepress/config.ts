import { defineConfig } from 'vitepress'
import { withMermaid } from 'vitepress-plugin-mermaid'
import { sidebar } from './pages'

// The site is served from /<repository name>/ on GitHub Pages.
const base = '/agent-lamp/'

export default withMermaid(
  defineConfig({
    title: 'Agent Lamp',
    base,
    cleanUrls: true,
    srcExclude: ['test/**'],
    head: [['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}logo.svg` }]],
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

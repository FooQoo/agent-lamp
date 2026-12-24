---
layout: home
pageClass: lamp-home
title: Agent Lamp
# The page itself is .vitepress/theme/Home.vue. The words in `glow` are green, and
# Japanese headlines break only between the parts of `text`.
home:
  headline: { text: [待っている, エージェントが、], glow: ひと目でわかる。 }
  tagline: Claude CodeとCodexの様子を、iPadに出しておくボードです。緑は完了、青は作業中。
  start: { text: はじめる, link: /ja/guide/getting-started }
  board: iPadに出したボード。終わった2つのチャットが明るい緑で、ほかは暗いまま
  points:
    - { title: 離れて読める, details: 画面いっぱいに大きく出ます。 }
    - { title: 止まるまで静か, details: 作業中は暗いままです。 }
    - { title: 設定いらず, details: プラグインを入れるだけです。 }
  install:
    title: ターミナルからインストール
    copy: コピー
    copied: コピーしました
    tools:
      - name: Claude Code
        commands: [claude plugin marketplace add FooQoo/agent-lamp, claude plugin install agent-lamp@agent-lamp]
        then: 入れたら、新しいセッションを始めます。
      - name: Codex
        commands: [codex plugin marketplace add FooQoo/agent-lamp, codex plugin add agent-lamp@agent-lamp]
        then: "入れたら、新しいセッションの `/hooks` でhookを信頼します。"
  closing: { text: [置いておくだけ。], glow: 光ったら、見る。 }
---

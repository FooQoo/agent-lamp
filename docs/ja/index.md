---
layout: home
pageClass: lamp-home
title: Agent Lamp
# The page itself is .vitepress/theme/Home.vue. The words in `glow` are green, and
# Japanese headlines break only between the parts of `text`.
home:
  headline: { text: [待っている, エージェントが、], glow: ひと目でわかる。 }
  tagline: Claude CodeとCodexの様子を、iPadに出しておくボードです。黄はあなた待ち、緑は完了、青は作業中。
  start: { text: はじめる, link: /ja/guide/getting-started }
  install:
    copy: コピー
    copied: コピーしました
    tools:
      - name: Claude Code
        commands: [claude plugin marketplace add FooQoo/agent-lamp, claude plugin install agent-lamp@agent-lamp]
      - name: Codex
        commands: [codex plugin marketplace add FooQoo/agent-lamp, codex plugin add agent-lamp@agent-lamp]
  meta: macOS · Windows · Linux · MIT License
  board: iPadに出したボード。終わった2つのチャットが明るい緑で、ほかは暗いまま
  points:
    - { title: 離れて読める, details: 画面いっぱいに大きく出ます。 }
    - { title: 止まるまで静か, details: 作業中は暗いままです。 }
    - { title: 手がかからない, details: 自動で動き出し、自動で止まります。 }
  closing: { text: [置いておくだけ。], glow: 光ったら、見る。 }
---

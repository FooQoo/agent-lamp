---
layout: home
pageClass: lamp-home
title: Agent Lamp
# The page itself is .vitepress/theme/Home.vue. The words in `glow` are green, and
# Japanese headlines break only between the parts of `text`.
home:
  headline: { text: [See which agent needs], glow: you. }
  tagline: A board for your iPad, for Claude Code and Codex. Yellow waits for you, green is done, blue is at work.
  start: { text: Get started, link: /guide/getting-started }
  install:
    copy: Copy
    copied: Copied
    tools:
      - name: Claude Code
        commands: [claude plugin marketplace add FooQoo/agent-lamp, claude plugin install agent-lamp@agent-lamp]
      - name: Codex
        commands: [codex plugin marketplace add FooQoo/agent-lamp, codex plugin add agent-lamp@agent-lamp]
  meta: macOS · Windows · Linux · MIT License
  board: The board on an iPad. Two finished chats are bright green, the others stay dark.
  points:
    - { title: Readable from afar, details: Cards fill the whole screen. }
    - { title: Calm until it matters, details: Dark while your agents work. }
    - { title: Runs by itself, details: Starts and stops with your sessions. }
  closing: { text: [Leave it on., Look up when it], glow: glows. }
---

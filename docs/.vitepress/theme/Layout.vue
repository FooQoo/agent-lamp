<script setup lang="ts">
import { computed } from 'vue'
import { useData } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import en from '../../images/en/mixed-device.png'
import ja from '../../images/ja/mixed-device.png'

const { lang } = useData()
const board = computed(() => (lang.value === 'ja'
  ? { src: ja, alt: 'iPadに出したAgent Lampのボード' }
  : { src: en, alt: 'The Agent Lamp board on an iPad' }))
</script>

<template>
  <DefaultTheme.Layout>
    <template #home-hero-image>
      <img class="home-board" :src="board.src" :alt="board.alt" />
    </template>
  </DefaultTheme.Layout>
</template>

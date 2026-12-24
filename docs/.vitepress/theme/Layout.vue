<script setup lang="ts">
import { watch } from 'vue'
import { useData } from 'vitepress'
import DefaultTheme from 'vitepress/theme'
import Home from './Home.vue'

// It changes only when the reader picks a language in the menu. See config.ts.
const { lang } = useData()
watch(lang, (chosen) => {
  try { localStorage.setItem('agent-lamp-lang', chosen) } catch { /* not allowed to keep it */ }
})
</script>

<template>
  <DefaultTheme.Layout>
    <template #home-hero-before><Home /></template>
  </DefaultTheme.Layout>
</template>

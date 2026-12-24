<script setup lang="ts">
import DefaultTheme from 'vitepress/theme'
import Home from './Home.vue'
</script>

<template>
  <DefaultTheme.Layout>
    <template #home-hero-before><Home /></template>
  </DefaultTheme.Layout>
</template>

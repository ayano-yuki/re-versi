<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const { result } = useWorkspace()
const number = new Intl.NumberFormat('ja-JP')
</script>
<template>
  <div class="stats-cards">
    <div class="stat-card">
      <span>
        <Icon name="layers" :size="15" />
        最短手数
      </span>
      <strong>
        {{ result?.counts?.turns ?? '—' }}
        <small>手</small>
      </strong>
    </div>
    <div class="stat-card">
      <span>
        <Icon name="search" :size="15" />
        探索した状態
      </span>
      <strong>
        {{ result ? number.format(result.stats.stored_states) : '—' }}
        <small>状態</small>
      </strong>
    </div>
    <div class="stat-card">
      <span>
        <Icon name="clock" :size="15" />
        探索時間
      </span>
      <strong>
        {{ result ? result.stats.elapsed_ms.toFixed(1) : '—' }}
        <small>ms</small>
      </strong>
    </div>
  </div>
</template>

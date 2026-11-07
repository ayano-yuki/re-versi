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
        探索量
      </span>
      <strong>
        {{ result ? number.format(result.stats.work_units ?? result.stats.stored_states) : '—' }}
        <small>回</small>
      </strong>
      <small v-if="result && (result.stats.sat_horizons ?? 0) > 0" class="solver-detail">
        盤面 {{ number.format(result.stats.stored_states) }} ＋制約競合
        {{ number.format(result.stats.sat_conflicts ?? 0) }}
      </small>
      <small v-if="result?.stats.cache_hit" class="solver-detail">計算済みの結果を再利用</small>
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

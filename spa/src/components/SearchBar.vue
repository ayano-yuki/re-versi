<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const {
  busy,
  error,
  notice,
  target,
  mode,
  maxStates,
  search,
  result,
  job,
  pending,
  cancelling,
  cancel,
  resume,
} = useWorkspace()
</script>
<template>
  <div class="search-section">
    <label class="limit-control">
      探索方法
      <select v-model="mode" :disabled="busy" aria-label="探索方法">
        <option value="complete">完了まで継続</option>
        <option value="bounded">探索量を指定</option>
      </select>
    </label>
    <label
      v-if="mode === 'bounded'"
      class="limit-control"
      title="盤面の登録数と、制約探索の競合数を合計した上限です。"
    >
      探索量の上限
      <select v-model.number="maxStates" :disabled="busy" aria-label="探索の上限">
        <option :value="10000">10,000 回</option>
        <option :value="100000">100,000 回</option>
        <option :value="500000">500,000 回</option>
      </select>
    </label>
    <button class="button primary search-button" :disabled="busy" @click="search">
      <span v-if="busy" class="spinner" />
      <Icon v-else name="sparkle" :size="18" />
      {{ busy ? '最短手順を探索中…' : '最短手順を探索' }}
      <Icon v-if="!busy" name="arrow" :size="18" />
    </button>
  </div>
  <div v-if="busy && job && pending" class="message search-progress" role="status">
    <div>
      <b>{{ job.status === 'queued' ? '探索の開始を待っています' : '最短手順を計算しています' }}</b>
      <p v-if="job.status === 'running'">
        探索量 {{ (job.progress.stats.work_units ?? 0).toLocaleString() }} 回 · 経過
        {{ (job.progress.stats.elapsed_ms / 1000).toFixed(1) }} 秒
      </p>
      <p>上限で打ち切らず、完了まで継続します。再読み込み後も続きを確認できます。</p>
    </div>
    <button class="button secondary" :disabled="cancelling" @click="cancel">
      {{ cancelling ? '停止中…' : '探索をキャンセル' }}
    </button>
  </div>
  <div v-if="!busy && pending" class="message search-progress">
    <button class="button secondary" @click="resume">探索状況を再取得</button>
    <button class="button secondary" :disabled="cancelling" @click="cancel">探索をキャンセル</button>
  </div>
  <p v-if="notice" class="message" role="status">{{ notice }}</p>
  <p v-if="error" class="message error-message" role="alert">
    <Icon name="warning" :size="17" />
    {{ error }}
  </p>
  <p v-else-if="result?.status === 'unreachable'" class="message warning-message" role="status">
    <Icon name="warning" :size="17" />
    この盤面に至る合法な手順はありません。中央の初期石などを確認してください。
  </p>
  <p v-else-if="result?.status === 'limit_reached'" class="message warning-message" role="status">
    <Icon name="clock" :size="17" />
    探索上限に達しました。到達可能かは未確定です。上限を増やして再試行できます。
  </p>
</template>

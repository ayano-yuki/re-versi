<script setup lang="ts">
import { computed } from 'vue'
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const { playback, result, view } = useWorkspace()
const { index, total, playing, speed, seek, toggle } = playback
const enabled = computed(() => result.value?.status === 'found' && total.value > 0)
function step(next: number) {
  view.value = 'replay'
  seek(next)
}
function togglePlayback() {
  view.value = 'replay'
  toggle()
}
</script>
<template>
  <div class="playback" :class="{ muted: !enabled }">
    <div class="playback-top">
      <span class="playback-caption">PLAYBACK</span>
      <span class="step-position">
        <b>{{ index }}</b>
        <span>/ {{ total }} 手</span>
      </span>
      <label class="playback-speed">
        <select v-model.number="speed" aria-label="再生速度">
          <option :value="1000">0.5×</option>
          <option :value="600">1×</option>
          <option :value="300">2×</option>
        </select>
      </label>
    </div>
    <input
      class="seek-slider"
      type="range"
      min="0"
      :max="total || 1"
      :value="index"
      :disabled="!enabled"
      aria-label="再生位置"
      @input="step(Number(($event.target as HTMLInputElement).value))"
    />
    <div class="transport">
      <button class="icon-button" aria-label="最初の手" :disabled="!enabled || index === 0" @click="step(0)">
        <Icon name="first" :size="17" />
      </button>
      <button
        class="icon-button"
        aria-label="前の手"
        :disabled="!enabled || index === 0"
        @click="step(index - 1)"
      >
        <Icon name="left" :size="20" />
      </button>
      <button
        class="play-button"
        :aria-label="playing ? '一時停止' : '自動再生'"
        :disabled="!enabled"
        @click="togglePlayback"
      >
        <Icon :name="playing ? 'pause' : 'play'" :size="17" />
      </button>
      <button
        class="icon-button"
        aria-label="次の手"
        :disabled="!enabled || index === total"
        @click="step(index + 1)"
      >
        <Icon name="right" :size="20" />
      </button>
      <button
        class="icon-button"
        aria-label="最後の手"
        :disabled="!enabled || index === total"
        @click="step(total)"
      >
        <Icon name="last" :size="17" />
      </button>
    </div>
  </div>
</template>

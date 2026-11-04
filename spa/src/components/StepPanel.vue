<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
import VirtualSteps from './VirtualSteps.vue'
const { result, busy, playback, view } = useWorkspace()
const { index, seek } = playback
function select(step: number) {
  view.value = 'replay'
  seek(step)
}
</script>
<template>
  <section class="card steps-card">
    <div class="card-heading">
      <div class="section-title">
        <Icon name="layers" :size="17" />
        <h2>再現の手順</h2>
      </div>
      <span v-if="result?.status === 'found'" class="success-badge">
        <Icon name="check" :size="12" />
        最短
      </span>
      <span v-else class="eyebrow">02 / REPLAY</span>
    </div>
    <template v-if="result?.status === 'found'">
      <div class="result-summary">
        <strong>
          {{ result.counts?.turns }}
          <span>手で、この盤面へ。</span>
        </strong>
        <p>
          着手 {{ result.counts?.placements }} 回
          <span>·</span>
          パス {{ result.counts?.passes }} 回
        </p>
      </div>
      <button class="initial-step" :class="{ selected: index === 0 }" @click="select(0)">
        <span class="step-order">00</span>
        <Icon name="grid" :size="16" />
        <span>初期配置</span>
      </button>
      <VirtualSteps
        v-if="result.steps.length"
        :steps="result.steps"
        :current="index"
        :N="result.N"
        @select="select"
      />
      <div v-else class="zero-state">
        <Icon name="check" :size="24" />
        <p>初期配置と一致しています。</p>
      </div>
      <div class="steps-footnote">
        <span class="legend-indicator" />
        手順をクリックして、その時点の盤面へ
      </div>
    </template>
    <div v-else class="empty-steps">
      <div class="empty-board-icon">
        <i />
        <i />
        <i />
        <i />
        <span class="orbit-ring" />
      </div>
      <strong>{{ busy ? '手順を探しています' : '盤面の、その先へ。' }}</strong>
      <p>
        {{
          busy
            ? '最短手順を確かめています。石の配置によっては時間がかかります。'
            : '盤面を入力して探索すると、ここに再現の手順が並びます。'
        }}
      </p>
      <span class="empty-pill">
        <Icon :name="busy ? 'clock' : 'play'" :size="12" />
        {{ busy ? 'SEARCHING' : 'READY TO REPLAY' }}
      </span>
    </div>
  </section>
  <div class="how-card">
    <span class="eyebrow">A LITTLE GUIDE</span>
    <h3>一手ずつ、確かめよう。</h3>
    <p>再生ボタンで自動再生。スライダーや手順リストから、好きな場面へ移動できます。</p>
    <div class="small-legend">
      <span>
        <i class="stone-swatch black" />
        黒から開始
      </span>
      <span>
        <Icon name="reset" :size="13" />
        パスも1手
      </span>
    </div>
  </div>
</template>

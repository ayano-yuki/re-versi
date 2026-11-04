<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { coordinate } from '../domain/board.ts'
import type { Step } from '../domain/types.ts'
const props = defineProps<{ steps: Step[]; current: number; N: number }>()
const emit = defineEmits<{ select: [index: number] }>()
const viewport = ref<HTMLElement>(),
  scroll = ref(0),
  height = 62
const start = computed(() => Math.max(0, Math.floor(scroll.value / height) - 3))
const visible = computed(() =>
  props.steps
    .slice(start.value, start.value + 15)
    .map((step, offset) => ({ step, index: start.value + offset })),
)
watch(
  () => props.current,
  async (current) => {
    await nextTick()
    const element = viewport.value
    if (!element || current === 0) {
      if (element) element.scrollTop = 0
      return
    }
    const top = (current - 1) * height
    if (top < element.scrollTop || top + height > element.scrollTop + element.clientHeight)
      element.scrollTop = Math.max(0, top - element.clientHeight / 2)
  },
)
</script>
<template>
  <div
    ref="viewport"
    class="steps-viewport"
    aria-label="探索された手順一覧"
    @scroll="scroll = ($event.target as HTMLElement).scrollTop"
  >
    <div :style="{ height: `${steps.length * height}px`, position: 'relative' }">
      <div class="virtual-step-group" :style="{ transform: `translateY(${start * height}px)` }">
        <button
          v-for="{ step, index } in visible"
          :key="index"
          class="step-row"
          :class="{ 'current-step': current === index + 1, 'past-step': current > index + 1 }"
          :aria-current="current === index + 1 ? 'step' : undefined"
          @click="emit('select', index + 1)"
        >
          <span class="step-order">{{ String(index + 1).padStart(2, '0') }}</span>
          <span class="stone-swatch" :class="step.player === 'b' ? 'black' : 'white'" />
          <span class="step-description">
            <b>
              {{ step.player === 'b' ? '黒' : '白' }}
              <span>{{ step.kind === 'pass' ? 'パス' : coordinate(step.row, step.col, N) }}</span>
            </b>
            <small>
              {{ step.kind === 'pass' ? '合法手がないためパス' : `${step.flipped.length}石を反転` }}
            </small>
          </span>
          <span v-if="current === index + 1" class="current-indicator" />
        </button>
      </div>
    </div>
  </div>
</template>

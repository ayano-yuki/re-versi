<script setup lang="ts">
import { computed } from 'vue'
import { useWorkspace } from '../composables/workspace.ts'
import { countCells } from '../domain/board.ts'
import BoardCanvas from './BoardCanvas.vue'
const { displayed, target, revision, editable, last, view, result, zoom, paintCell } = useWorkspace()
const counts = computed(() => {
  revision.value
  return countCells(displayed.value)
})
const lastIndex = computed(() =>
  last.value?.kind === 'place' ? last.value.row * target.value.N + last.value.col : null,
)
</script>
<template>
  <div class="board-stage-heading">
    <span class="board-size-caption">{{ target.N }} × {{ target.N }} BOARD</span>
    <div v-if="result?.status === 'found'" class="view-switch">
      <button :class="{ selected: view === 'target' }" @click="view = 'target'">目標</button>
      <button :class="{ selected: view === 'replay' }" @click="view = 'replay'">再生</button>
    </div>
    <span v-else class="edit-hint">クリック・ドラッグで石を配置</span>
  </div>
  <div class="board-scroll">
    <div class="board-zoom" :style="{ width: `${zoom * 100}%` }">
      <BoardCanvas
        :cells="displayed"
        :N="target.N"
        :revision="revision"
        :editable="editable"
        :last="lastIndex"
        @paint="paintCell"
      />
    </div>
  </div>
  <div class="board-bottom">
    <div class="stone-counts">
      <span>
        <i class="stone-swatch black" />
        黒
        <b>{{ counts.black }}</b>
      </span>
      <span>
        <i class="stone-swatch white" />
        白
        <b>{{ counts.white }}</b>
      </span>
      <span class="empty-count">
        空き
        <b>{{ counts.empty }}</b>
      </span>
    </div>
    <label class="zoom-control">
      表示倍率
      <select v-model.number="zoom" aria-label="表示倍率">
        <option :value="1">100%</option>
        <option :value="1.5">150%</option>
        <option :value="2">200%</option>
        <option :value="4">400%</option>
      </select>
    </label>
  </div>
</template>

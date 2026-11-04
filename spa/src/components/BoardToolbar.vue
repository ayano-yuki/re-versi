<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const { target, brush, inputMode, busy, changeSize, reset, clear } = useWorkspace()
const sizes = Array.from({ length: 49 }, (_, index) => 4 + index * 2)
</script>
<template>
  <div class="card-heading">
    <div class="section-title">
      <Icon name="grid" :size="17" />
      <h2>目標の盤面</h2>
    </div>
    <span class="eyebrow">01 / BOARD EDITOR</span>
  </div>
  <div class="editor-tabs" role="tablist" aria-label="入力方法">
    <button
      role="tab"
      :aria-selected="inputMode === 'board'"
      :class="{ selected: inputMode === 'board' }"
      :disabled="busy"
      @click="inputMode = 'board'"
    >
      <Icon name="grid" :size="15" />
      ビジュアル入力
    </button>
    <button
      role="tab"
      :aria-selected="inputMode === 'json'"
      :class="{ selected: inputMode === 'json' }"
      :disabled="busy"
      @click="inputMode = 'json'"
    >
      <Icon name="code" :size="15" />
      JSON入力
    </button>
  </div>
  <div v-if="inputMode === 'board'" class="board-toolbar">
    <label class="size-label">
      サイズ
      <select
        aria-label="盤面サイズ"
        :value="target.N"
        :disabled="busy"
        @change="changeSize(Number(($event.target as HTMLSelectElement).value))"
      >
        <option v-for="n in sizes" :key="n" :value="n">{{ n }} × {{ n }}</option>
      </select>
    </label>
    <div class="paint-tools" role="group" aria-label="描画する石">
      <button
        :class="{ chosen: brush === 'b' }"
        :aria-pressed="brush === 'b'"
        :disabled="busy"
        aria-label="黒石を描画"
        @click="brush = 'b'"
      >
        <span class="stone-swatch black" />
        黒
      </button>
      <button
        :class="{ chosen: brush === 'w' }"
        :aria-pressed="brush === 'w'"
        :disabled="busy"
        aria-label="白石を描画"
        @click="brush = 'w'"
      >
        <span class="stone-swatch white" />
        白
      </button>
      <button
        :class="{ chosen: brush === 'n' }"
        :aria-pressed="brush === 'n'"
        :disabled="busy"
        aria-label="石を消す"
        @click="brush = 'n'"
      >
        <Icon name="eraser" :size="16" />
      </button>
    </div>
    <div class="board-toolbar-actions">
      <button
        class="icon-button"
        title="初期配置に戻す"
        aria-label="初期配置に戻す"
        :disabled="busy"
        @click="reset"
      >
        <Icon name="reset" :size="16" />
      </button>
      <button class="text-button" :disabled="busy" @click="clear">クリア</button>
    </div>
  </div>
</template>

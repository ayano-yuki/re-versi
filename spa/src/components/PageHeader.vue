<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
import Icon from './Icon.vue'
const { download } = useWorkspace()
</script>
<template>
  <header class="page-header">
    <div>
      <div class="breadcrumb">
        WORKSPACE
        <span>/</span>
        BOARD REPLAY
      </div>
      <h1>
        盤面を、手順へ
        <span>。</span>
      </h1>
      <p>目標の盤面をつくって、そこに至る最短の手順をたどる。</p>
    </div>
    <div class="header-actions">
      <details class="help-popover">
        <summary>
          <Icon name="help" :size="17" />
          使い方
        </summary>
        <div>
          <strong>3ステップではじめよう</strong>
          <p>
            ① サイズと石を選び、目標盤面を編集。
            <br />
            ②「最短手順を探索」を実行。
            <br />
            ③ 再生ボタンや手順リストで確認。
          </p>
          <small>JSONでは n＝空き、b＝黒、w＝白です。</small>
        </div>
      </details>
      <button class="button secondary export-button" @click="download">
        <Icon name="download" :size="16" />
        JSONを書き出す
      </button>
    </div>
  </header>
</template>

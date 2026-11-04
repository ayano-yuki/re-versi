<script setup lang="ts">
import { useWorkspace } from '../composables/workspace.ts'
const { json, updateJson, busy } = useWorkspace()
</script>
<template>
  <div class="json-editor">
    <div class="json-label">
      <label for="board-json">盤面JSON</label>
      <span>n 空き / b 黒 / w 白</span>
    </div>
    <textarea
      id="board-json"
      :value="json"
      :disabled="busy"
      spellcheck="false"
      @input="updateJson(($event.target as HTMLTextAreaElement).value)"
    />
    <small>「N」にサイズ、「board」に各行の文字列を指定します。</small>
  </div>
</template>

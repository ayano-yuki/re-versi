<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { coordinate } from '../domain/board.ts'
import { CANVAS_SIDE, drawBoard, hitCell } from '../domain/draw.ts'
const props = defineProps<{
  cells: Uint8Array
  N: number
  revision: number
  editable: boolean
  last: number | null
}>()
const emit = defineEmits<{ paint: [row: number, col: number] }>()
const canvas = ref<HTMLCanvasElement>(),
  cursor = ref<number | null>(null),
  focused = ref(false)
const hovered = ref('')
let previous = -1
function draw() {
  if (canvas.value)
    drawBoard(canvas.value, props.cells, props.N, props.last, focused.value ? cursor.value : null)
}
function pointer(event: PointerEvent, down = false) {
  const cell = canvas.value && hitCell(event, canvas.value, props.N)
  if (!cell) {
    hovered.value = ''
    previous = -1
    return
  }
  const [row, col] = cell
  hovered.value = coordinate(row, col, props.N)
  cursor.value = row * props.N + col
  if (props.editable && (down || event.buttons === 1) && previous !== cursor.value) {
    emit('paint', row, col)
    previous = cursor.value
  }
  draw()
}
function keyboard(event: KeyboardEvent) {
  const current = cursor.value ?? 0
  let row = Math.floor(current / props.N),
    col = current % props.N
  if (event.key === 'ArrowUp') row--
  else if (event.key === 'ArrowDown') row++
  else if (event.key === 'ArrowLeft') col--
  else if (event.key === 'ArrowRight') col++
  else if (event.key === ' ' || event.key === 'Enter') {
    if (props.editable) emit('paint', row, col)
  } else return
  event.preventDefault()
  row = Math.max(0, Math.min(props.N - 1, row))
  col = Math.max(0, Math.min(props.N - 1, col))
  cursor.value = row * props.N + col
  hovered.value = coordinate(row, col, props.N)
  draw()
}
watch(() => [props.cells, props.N, props.revision, props.last], draw, { flush: 'post' })
onMounted(draw)
function pointerDown(event: PointerEvent) {
  previous = -1
  pointer(event, true)
}
function pointerLeave() {
  hovered.value = ''
  previous = -1
}
function focus() {
  focused.value = true
  cursor.value ??= 0
  draw()
}
function blur() {
  focused.value = false
  draw()
}
</script>
<template>
  <canvas
    ref="canvas"
    class="othello-canvas"
    :class="{ 'read-only': !editable }"
    :width="CANVAS_SIDE"
    :height="CANVAS_SIDE"
    tabindex="0"
    :aria-label="`${N}×${N}の${editable ? '編集用' : '再生用'}盤面。${editable ? '矢印キーで移動、スペースで描画。' : '手順ボタンで前後に移動できます。'}${hovered}`"
    @pointerdown="pointerDown"
    @pointermove="pointer($event)"
    @pointerup="previous = -1"
    @pointerleave="pointerLeave"
    @keydown="keyboard"
    @focus="focus"
    @blur="blur"
  />
</template>

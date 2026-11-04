import { computed, onUnmounted, ref, shallowRef } from 'vue'
import { Replay } from '../domain/replay.ts'
import type { SolveResult } from '../domain/types.ts'

export function usePlayback() {
  const replay = shallowRef<Replay | null>(null)
  const index = ref(0),
    playing = ref(false),
    speed = ref(600),
    revision = ref(0)
  let timer: ReturnType<typeof setTimeout> | undefined
  const total = computed(() => replay.value?.steps.length ?? 0)
  const cells = computed(() => {
    revision.value
    return replay.value?.cells ?? new Uint8Array()
  })
  const last = computed(() => replay.value?.steps[index.value - 1] ?? null)
  function pause() {
    clearTimeout(timer)
    playing.value = false
  }
  function seek(next: number) {
    pause()
    move(next)
  }
  function move(next: number) {
    replay.value?.seek(next)
    index.value = replay.value?.index ?? 0
    revision.value++
  }
  function tick() {
    if (!playing.value) return
    if (index.value >= total.value) {
      pause()
      return
    }
    move(index.value + 1)
    timer = setTimeout(tick, speed.value)
  }
  function toggle() {
    if (playing.value) {
      pause()
      return
    }
    if (index.value === total.value) move(0)
    playing.value = true
    tick()
  }
  function load(result: SolveResult | null) {
    pause()
    replay.value = result?.status === 'found' ? new Replay(result) : null
    index.value = 0
    revision.value++
  }
  onUnmounted(pause)
  return { index, playing, speed, revision, total, cells, last, seek, toggle, load, pause }
}

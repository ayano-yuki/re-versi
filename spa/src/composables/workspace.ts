import { computed, inject, provide, ref, shallowRef, watch } from 'vue'
import type { InjectionKey } from 'vue'
import { cellsOf, initialBoard, paint, parseBoard } from '../domain/board.ts'
import type { BoardInput, Cell } from '../domain/types.ts'
import { downloadBoard } from '../services/download.ts'
import { usePlayback } from './usePlayback.ts'
import { useSolver } from './useSolver.ts'
import eight from '../samples/eight.json'
import four from '../samples/four.json'
import hundred from '../samples/hundred.json'

function createWorkspace() {
  const target = shallowRef<BoardInput>(eight)
  const brush = ref<Cell>('b'),
    inputMode = ref<'board' | 'json'>('board')
  const view = ref<'target' | 'replay'>('target'),
    json = ref(JSON.stringify(eight, null, 2))
  const zoom = ref(1),
    editRevision = ref(0),
    playback = usePlayback()
  const { invalidate: invalidateSearch, ...solver } = useSolver({
    input: () => parseBoard(inputMode.value === 'json' ? json.value : JSON.stringify(target.value)),
    started: playback.pause,
    restored: (input) => load(input),
    completed(response) {
      playback.load(response)
      view.value = response.status === 'found' ? 'replay' : 'target'
    },
  })
  const { busy, error, result } = solver
  const targetCells = computed(() => cellsOf(target.value))
  const displayed = computed(() =>
    view.value === 'replay' && result.value?.status === 'found' ? playback.cells.value : targetCells.value,
  )
  const revision = computed(() => editRevision.value + playback.revision.value)
  const last = computed(() => (view.value === 'replay' ? playback.last.value : null))
  const editable = computed(() => view.value === 'target' && inputMode.value === 'board' && !busy.value)
  function invalidate() {
    invalidateSearch()
    playback.load(null)
    view.value = 'target'
    editRevision.value++
  }
  function load(board: BoardInput) {
    if (busy.value) return
    target.value = board
    json.value = JSON.stringify(board, null, 2)
    zoom.value = 1
    invalidate()
  }
  function paintCell(row: number, col: number) {
    if (!editable.value) return
    target.value = paint(target.value, row, col, brush.value)
    json.value = JSON.stringify(target.value, null, 2)
    invalidate()
  }
  function changeSize(size: number) {
    if (!Number.isInteger(size) || size < 4 || size > 100 || size % 2) return
    load(initialBoard(size))
  }
  function updateJson(text: string) {
    json.value = text
    invalidate()
    try {
      target.value = parseBoard(text)
    } catch (caught) {
      error.value = (caught as Error).message
    }
  }
  function sample(name: string) {
    inputMode.value = 'board'
    load(name === 'four' ? four : name === 'hundred' ? hundred : eight)
  }
  watch(view, (value) => {
    if (value === 'target') playback.pause()
  })
  return {
    ...solver,
    target,
    brush,
    inputMode,
    view,
    json,
    zoom,
    displayed,
    revision,
    last,
    editable,
    playback,
    load,
    paintCell,
    changeSize,
    updateJson,
    sample,
    download: () => downloadBoard(target.value),
    reset: () => load(initialBoard(target.value.N)),
    clear: () => load({ N: target.value.N, board: Array(target.value.N).fill('n'.repeat(target.value.N)) }),
  }
}

export type Workspace = ReturnType<typeof createWorkspace>
const key: InjectionKey<Workspace> = Symbol('workspace')
export function provideWorkspace() {
  const workspace = createWorkspace()
  provide(key, workspace)
  return workspace
}
export function useWorkspace() {
  const value = inject(key)
  if (!value) throw new Error('Workspace is unavailable')
  return value
}

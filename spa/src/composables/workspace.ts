import { computed, inject, onMounted, provide, ref, shallowRef, watch } from 'vue'
import type { InjectionKey } from 'vue'
import { cellsOf, initialBoard, paint, parseBoard } from '../domain/board.ts'
import type { BoardInput, Cell, Connection, SolveResult } from '../domain/types.ts'
import * as api from '../services/api.ts'
import { downloadBoard } from '../services/download.ts'
import { usePlayback } from './usePlayback.ts'
import eight from '../samples/eight.json'
import four from '../samples/four.json'
import hundred from '../samples/hundred.json'

function createWorkspace() {
  const target = shallowRef<BoardInput>(eight)
  const brush = ref<Cell>('b'),
    inputMode = ref<'board' | 'json'>('board')
  const view = ref<'target' | 'replay'>('target'),
    json = ref(JSON.stringify(eight, null, 2))
  const busy = ref(false),
    error = ref(''),
    connection = ref<Connection>('checking')
  const result = shallowRef<SolveResult | null>(null),
    maxStates = ref(100_000)
  const zoom = ref(1),
    editRevision = ref(0),
    playback = usePlayback()
  const targetCells = computed(() => cellsOf(target.value))
  const displayed = computed(() =>
    view.value === 'replay' && result.value?.status === 'found' ? playback.cells.value : targetCells.value,
  )
  const revision = computed(() => editRevision.value + playback.revision.value)
  const last = computed(() => (view.value === 'replay' ? playback.last.value : null))
  const editable = computed(() => view.value === 'target' && inputMode.value === 'board' && !busy.value)
  function invalidate() {
    result.value = null
    playback.load(null)
    view.value = 'target'
    error.value = ''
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
  async function checkConnection() {
    connection.value = 'checking'
    connection.value = (await api.health()) ? 'online' : 'offline'
  }
  async function search() {
    if (busy.value) return
    let input: BoardInput
    try {
      input = parseBoard(inputMode.value === 'json' ? json.value : JSON.stringify(target.value))
    } catch (caught) {
      error.value = (caught as Error).message
      return
    }
    busy.value = true
    error.value = ''
    playback.pause()
    try {
      const response = await api.solve(input, maxStates.value)
      result.value = response
      playback.load(response)
      connection.value = 'online'
      if (response.status === 'found') view.value = 'replay'
      else view.value = 'target'
    } catch (caught) {
      error.value = (caught as Error).message
      await checkConnection()
    } finally {
      busy.value = false
    }
  }
  function sample(name: string) {
    inputMode.value = 'board'
    load(name === 'four' ? four : name === 'hundred' ? hundred : eight)
  }
  onMounted(checkConnection)
  watch(view, (value) => {
    if (value === 'target') playback.pause()
  })
  return {
    target,
    brush,
    inputMode,
    view,
    json,
    busy,
    error,
    connection,
    result,
    maxStates,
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
    checkConnection,
    search,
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

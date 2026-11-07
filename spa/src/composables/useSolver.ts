import { onMounted, ref, shallowRef } from 'vue'
import type { BoardInput, Connection, SearchMode, SolveResult } from '../domain/types.ts'
import * as api from '../services/api.ts'
import { useSearchJob } from './useSearchJob.ts'

type SearchHooks = {
  input: () => BoardInput
  started: () => void
  completed: (response: SolveResult) => void
  restored?: (input: BoardInput) => void
}

export function useSolver(hooks: SearchHooks) {
  const busy = ref(false)
  const error = ref('')
  const notice = ref('')
  const connection = ref<Connection>('checking')
  const result = shallowRef<SolveResult | null>(null)
  const maxStates = ref(100_000)
  const mode = ref<SearchMode>('complete')
  const jobs = useSearchJob()
  function invalidate() {
    result.value = null
    error.value = ''
    notice.value = ''
  }
  async function checkConnection() {
    connection.value = 'checking'
    connection.value = (await api.health()) ? 'online' : 'offline'
  }
  async function perform(work: () => Promise<SolveResult | null>) {
    busy.value = true
    error.value = ''
    notice.value = ''
    hooks.started()
    try {
      const response = await work()
      connection.value = 'online'
      if (response) {
        result.value = response
        hooks.completed(response)
      } else {
        result.value = null
        notice.value = '探索をキャンセルしました。'
      }
    } catch (caught) {
      error.value = (caught as Error).message
      await checkConnection()
    } finally {
      busy.value = false
    }
  }
  async function search() {
    if (busy.value) return
    let input: BoardInput
    try {
      input = hooks.input()
    } catch (caught) {
      error.value = (caught as Error).message
      return
    }
    await perform(() =>
      mode.value === 'complete' ? jobs.start(input) : api.solve(input, maxStates.value),
    )
  }
  async function resume() {
    if (busy.value || !jobs.pending.value) return
    hooks.restored?.(jobs.pending.value.input)
    mode.value = 'complete'
    await perform(jobs.resume)
  }
  async function cancel() {
    try {
      await jobs.cancel()
      if (!busy.value && !jobs.pending.value) notice.value = '探索をキャンセルしました。'
    } catch (caught) {
      error.value = (caught as Error).message
    }
  }
  onMounted(async () => {
    await checkConnection()
    if (jobs.pending.value) await resume()
  })
  return {
    busy,
    error,
    notice,
    connection,
    result,
    maxStates,
    mode,
    invalidate,
    checkConnection,
    search,
    resume,
    cancel,
    job: jobs.job,
    pending: jobs.pending,
    cancelling: jobs.cancelling,
  }
}

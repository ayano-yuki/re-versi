import { onUnmounted, ref, shallowRef } from 'vue'
import type { BoardInput, SearchJob, SolveResult } from '../domain/types.ts'
import * as api from '../services/jobs.ts'
import { ApiError } from '../services/transport.ts'
import { readPending, savePending, type PendingSearch } from '../services/pendingSearch.ts'

export function useSearchJob() {
  const job = shallowRef<SearchJob | null>(null)
  const pending = shallowRef<PendingSearch | null>(readPending())
  const cancelling = ref(false)
  let controller: AbortController | undefined
  function remember(value: PendingSearch | null) {
    pending.value = value
    savePending(value)
  }
  function newSignal() {
    controller?.abort()
    controller = new AbortController()
    return controller.signal
  }
  async function track(view: SearchJob, signal: AbortSignal): Promise<SolveResult | null> {
    while (true) {
      job.value = view
      if (view.status === 'completed' || view.status === 'cancelled') {
        remember(null)
        if (view.status === 'completed' && !view.result) throw new Error('探索結果がありません。')
        return view.result
      }
      if (view.status === 'failed') {
        remember(null)
        throw new Error(view.error ?? '探索処理に失敗しました。')
      }
      await pause(signal)
      view = await api.status(view.id, signal)
    }
  }
  async function start(input: BoardInput) {
    const signal = newSignal()
    const view = await api.start(input, signal)
    remember({ id: view.id, input })
    return track(view, signal)
  }
  async function resume() {
    const saved = pending.value
    if (!saved) return null
    const signal = newSignal()
    try {
      return await track(await api.status(saved.id, signal), signal)
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) remember(null)
      throw error
    }
  }
  async function cancel() {
    if (!pending.value || cancelling.value) return
    cancelling.value = true
    try {
      job.value = await api.cancel(pending.value.id)
      if (job.value.status === 'cancelled' || job.value.status === 'completed') remember(null)
    } finally {
      cancelling.value = false
    }
  }
  onUnmounted(() => controller?.abort())
  return { job, pending, cancelling, start, resume, cancel }
}

function pause(signal: AbortSignal) {
  return new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => {
      signal.removeEventListener('abort', abort)
      resolve()
    }, 500)
    function abort() {
      clearTimeout(timer)
      reject(signal.reason)
    }
    signal.addEventListener('abort', abort, { once: true })
    if (signal.aborted) abort()
  })
}

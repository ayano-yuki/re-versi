import type { BoardInput, SearchJob } from '../domain/types.ts'
import { request } from './transport.ts'

async function call(path: string, method: string, body?: BoardInput, signal?: AbortSignal) {
  const timeout = AbortSignal.timeout(10_000)
  const view = await request<SearchJob>(
    path,
    method,
    body,
    signal ? AbortSignal.any([signal, timeout]) : timeout,
  )
  if (!view.id || !['queued', 'running', 'completed', 'cancelled', 'failed'].includes(view.status))
    throw new Error('探索APIの応答形式を確認してください。')
  return view
}
export const start = (input: BoardInput, signal?: AbortSignal) => call('/v1/searches', 'POST', input, signal)
export const status = (id: string, signal?: AbortSignal) =>
  call(`/v1/searches/${encodeURIComponent(id)}`, 'GET', undefined, signal)
export const cancel = (id: string) => call(`/v1/searches/${encodeURIComponent(id)}`, 'DELETE')

import type { BoardInput, SolveResult } from '../domain/types.ts'

const base = (import.meta.env.VITE_API_BASE_URL ?? '/api').replace(/\/$/, '')

export async function health(): Promise<boolean> {
  try {
    const response = await fetch(`${base}/health`, { signal: AbortSignal.timeout(2500) })
    return response.ok && (await response.json()).status === 'ok'
  } catch {
    return false
  }
}

export async function solve(input: BoardInput, maxStates: number): Promise<SolveResult> {
  let response: Response
  try {
    response = await fetch(`${base}/v1/solve`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ ...input, max_states: maxStates }),
    })
  } catch {
    throw new Error('APIに接続できません。Rust APIが起動しているか確認してください。')
  }
  const data = await response.json().catch(() => null)
  if (!response.ok) throw new Error(data?.error?.message ?? `APIエラーが発生しました（${response.status}）。`)
  if (!data || !['found', 'unreachable', 'limit_reached'].includes(data.status))
    throw new Error('APIの応答形式を確認してください。')
  return data as SolveResult
}

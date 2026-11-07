import type { BoardInput, SolveResult } from '../domain/types.ts'
import { request } from './transport.ts'

export async function health(): Promise<boolean> {
  try {
    const data = await request<{ status: string }>('/health', 'GET', undefined, AbortSignal.timeout(2500))
    return data.status === 'ok'
  } catch {
    return false
  }
}

export async function solve(input: BoardInput, maxStates: number): Promise<SolveResult> {
  const data = await request<SolveResult>('/v1/solve', 'POST', { ...input, max_states: maxStates })
  if (!['found', 'unreachable', 'limit_reached'].includes(data.status))
    throw new Error('APIの応答形式を確認してください。')
  return data
}

import type { BoardInput } from '../domain/types.ts'
import { parseBoard } from '../domain/board.ts'

export type PendingSearch = { id: string; input: BoardInput }
const key = 'othello.pending-search.v1'

export function readPending(): PendingSearch | null {
  try {
    const stored = JSON.parse(sessionStorage.getItem(key) ?? 'null')
    if (!stored || typeof stored.id !== 'string') return null
    const input = parseBoard(JSON.stringify(stored.input))
    return { id: stored.id, input }
  } catch {
    return null
  }
}
export function savePending(value: PendingSearch | null) {
  try {
    if (value) sessionStorage.setItem(key, JSON.stringify(value))
    else sessionStorage.removeItem(key)
  } catch {
    /* Polling still works if browser storage is unavailable. */
  }
}

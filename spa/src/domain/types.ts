export type Cell = 'n' | 'b' | 'w'
export type Player = 'b' | 'w'
export type BoardInput = { N: number; board: string[] }
export type Step = { player: Player } & (
  { kind: 'place'; row: number; col: number; flipped: [number, number][] } | { kind: 'pass' }
)
export type SolveResult = {
  status: 'found' | 'unreachable' | 'limit_reached'
  N: number
  initial_board: string[]
  steps: Step[]
  counts: { turns: number; placements: number; passes: number } | null
  stats: {
    expanded_states: number
    stored_states: number
    work_units?: number
    sat_conflicts?: number
    sat_decisions?: number
    sat_horizons?: number
    elapsed_ms: number
    cache_hit?: boolean
  }
}
export type Connection = 'checking' | 'online' | 'offline'
export type SearchMode = 'complete' | 'bounded'
export type SearchJob = {
  id: string
  status: 'queued' | 'running' | 'completed' | 'cancelled' | 'failed'
  reused: boolean
  progress: { phase: string; horizon: number; stats: SolveResult['stats'] }
  result: SolveResult | null
  error: string | null
}

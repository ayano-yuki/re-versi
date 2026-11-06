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
  }
}
export type Connection = 'checking' | 'online' | 'offline'

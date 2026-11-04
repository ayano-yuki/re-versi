import { cellsOf } from './board.ts'
import type { SolveResult } from './types.ts'

/** One mutable board; seeking applies or reverses only changed squares. */
export class Replay {
  readonly cells: Uint8Array
  readonly size: number
  readonly steps: SolveResult['steps']
  index = 0

  constructor(result: SolveResult) {
    this.size = result.N
    this.cells = cellsOf({ N: result.N, board: result.initial_board })
    this.steps = result.steps
  }

  seek(index: number): Uint8Array {
    const next = Math.max(0, Math.min(this.steps.length, Math.trunc(index)))
    while (this.index < next) this.apply(this.index++, false)
    while (this.index > next) this.apply(--this.index, true)
    return this.cells
  }

  private apply(index: number, reverse: boolean) {
    const step = this.steps[index]
    if (step.kind === 'pass') return
    const own = step.player === 'b' ? 1 : 2
    this.cells[step.row * this.size + step.col] = reverse ? 0 : own
    for (const [row, col] of step.flipped) this.cells[row * this.size + col] = reverse ? 3 - own : own
  }
}

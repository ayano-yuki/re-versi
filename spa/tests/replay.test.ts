import test from 'node:test'
import assert from 'node:assert/strict'
import { Replay } from '../src/domain/replay.ts'
import { cellsOf } from '../src/domain/board.ts'
import type { SolveResult } from '../src/domain/types.ts'

const result: SolveResult = {
  status: 'found',
  N: 4,
  initial_board: ['nnnn', 'nwbn', 'nbwn', 'nnnn'],
  steps: [
    { kind: 'place', player: 'b', row: 0, col: 1, flipped: [[1, 1]] },
    { kind: 'pass', player: 'w' },
  ],
  counts: { turns: 2, placements: 1, passes: 1 },
  stats: { stored_states: 3, expanded_states: 2, elapsed_ms: 1 },
}

test('seeking applies deltas and reverses them without copying the board', () => {
  const replay = new Replay(result),
    original = replay.cells
  replay.seek(1)
  assert.deepEqual(replay.cells, cellsOf({ N: 4, board: ['nbnn', 'nbbn', 'nbwn', 'nnnn'] }))
  const after = [...replay.cells]
  replay.seek(2)
  assert.deepEqual([...replay.cells], after)
  replay.seek(0)
  assert.deepEqual(replay.cells, cellsOf({ N: 4, board: result.initial_board }))
  assert.equal(replay.cells, original)
})

test('seek clamps to a valid integer step and works repeatedly', () => {
  const replay = new Replay(result)
  replay.seek(999)
  assert.equal(replay.index, 2)
  replay.seek(-5)
  assert.equal(replay.index, 0)
  replay.seek(1.9)
  assert.equal(replay.index, 1)
  replay.seek(0)
  replay.seek(2)
  assert.equal(replay.index, 2)
})

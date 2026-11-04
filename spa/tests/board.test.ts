import test from 'node:test'
import assert from 'node:assert/strict'
import { cellsOf, countCells, initialBoard, paint, parseBoard } from '../src/domain/board.ts'

test('validates JSON rows individually and normalizes legacy symbols', () => {
  const board = parseBoard(JSON.stringify({ N: 4, board: ['....', '.WB.', '.BW.', '....'] }))
  assert.deepEqual(board, initialBoard(4))
  for (const value of ['{', 'null', '{"N":3,"board":[]}', '{"N":4,"board":["nnn","nwbnn","nbwn","nnnn"]}']) {
    assert.throws(() => parseBoard(value))
  }
})

test('painting preserves the source and updates stone counts', () => {
  const initial = initialBoard(8)
  const next = paint(initial, 0, 0, 'b')
  assert.equal(initial.board[0], 'nnnnnnnn')
  assert.equal(next.board[0], 'bnnnnnnn')
  assert.deepEqual(countCells(cellsOf(next)), { black: 3, white: 2, empty: 59 })
})

test('supports all 100x100 cells', () => {
  const board = initialBoard(100)
  assert.equal(cellsOf(parseBoard(JSON.stringify(board))).length, 10000)
  assert.equal(paint(board, 99, 99, 'w').board[99][99], 'w')
})

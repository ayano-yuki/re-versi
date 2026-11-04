import type { BoardInput, Cell } from './types.ts'

export function initialBoard(N: number): BoardInput {
  const rows = Array.from({ length: N }, () => Array<string>(N).fill('n'))
  const a = N / 2 - 1,
    b = N / 2
  rows[a][a] = rows[b][b] = 'w'
  rows[a][b] = rows[b][a] = 'b'
  return { N, board: rows.map((row) => row.join('')) }
}

export function parseBoard(text: string): BoardInput {
  let value: unknown
  try {
    value = JSON.parse(text)
  } catch {
    throw new Error('JSONの書式を確認してください。キーと文字列は " で囲みます。')
  }
  if (!value || typeof value !== 'object')
    throw new Error('Nとboardを持つJSONオブジェクトを入力してください。')
  const { N, board } = value as Partial<BoardInput>
  if (!Number.isInteger(N) || N! < 4 || N! > 100 || N! % 2)
    throw new Error('盤面サイズNは4〜100の偶数にしてください。')
  if (!Array.isArray(board) || board.length !== N) throw new Error(`盤面は${N}行必要です。`)
  const rows = board.map((row, index) => {
    if (typeof row !== 'string' || row.length !== N) throw new Error(`${index + 1}行目は${N}マス必要です。`)
    const normalized = row.toLowerCase().replaceAll('.', 'n')
    if (!/^[nbw]+$/.test(normalized))
      throw new Error(`${index + 1}行目に使えない文字があります。n・b・wで入力してください。`)
    return normalized
  })
  return { N: N!, board: rows }
}

export function cellsOf(board: BoardInput): Uint8Array {
  return Uint8Array.from(board.board.join(''), (cell) => (cell === 'b' ? 1 : cell === 'w' ? 2 : 0))
}

export function paint(board: BoardInput, row: number, col: number, cell: Cell): BoardInput {
  const rows = [...board.board]
  rows[row] = rows[row].slice(0, col) + cell + rows[row].slice(col + 1)
  return { N: board.N, board: rows }
}

export function coordinate(row: number, col: number, N: number): string {
  return N <= 26 ? `${String.fromCharCode(65 + col)}${row + 1}` : `${row + 1}行 ${col + 1}列`
}

export function countCells(cells: Uint8Array) {
  let black = 0,
    white = 0
  for (const cell of cells) {
    if (cell === 1) black++
    else if (cell === 2) white++
  }
  return { black, white, empty: cells.length - black - white }
}

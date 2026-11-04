import type { BoardInput } from '../domain/types.ts'

export function downloadBoard(board: BoardInput) {
  const url = URL.createObjectURL(new Blob([JSON.stringify(board, null, 2)], { type: 'application/json' }))
  const link = document.createElement('a')
  link.href = url
  link.download = `othello-${board.N}x${board.N}.json`
  link.click()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

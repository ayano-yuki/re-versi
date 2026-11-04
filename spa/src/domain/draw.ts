const GUTTER = 25,
  SIDE = 560
export const CANVAS_SIDE = SIDE + GUTTER * 2
export function hitCell(event: PointerEvent, canvas: HTMLCanvasElement, N: number) {
  const rect = canvas.getBoundingClientRect()
  const x = ((event.clientX - rect.left) * CANVAS_SIDE) / rect.width - GUTTER
  const y = ((event.clientY - rect.top) * CANVAS_SIDE) / rect.height - GUTTER
  return x >= 0 && y >= 0 && x < SIDE && y < SIDE
    ? ([Math.floor((y / SIDE) * N), Math.floor((x / SIDE) * N)] as const)
    : null
}
export function drawBoard(
  canvas: HTMLCanvasElement,
  cells: Uint8Array,
  N: number,
  last: number | null,
  cursor: number | null,
) {
  const ratio = Math.min(window.devicePixelRatio || 1, 2)
  canvas.width = CANVAS_SIDE * ratio
  canvas.height = CANVAS_SIDE * ratio
  const ctx = canvas.getContext('2d')!
  ctx.scale(ratio, ratio)
  ctx.clearRect(0, 0, CANVAS_SIDE, CANVAS_SIDE)
  ctx.fillStyle = '#f7f8f2'
  ctx.fillRect(0, 0, CANVAS_SIDE, CANVAS_SIDE)
  const cell = SIDE / N
  ctx.fillStyle = '#2e745c'
  ctx.fillRect(GUTTER, GUTTER, SIDE, SIDE)
  ctx.strokeStyle = '#1e5947'
  ctx.lineWidth = N > 30 ? 0.45 : 0.9
  ctx.beginPath()
  for (let i = 0; i <= N; i++) {
    const p = GUTTER + i * cell
    ctx.moveTo(p, GUTTER)
    ctx.lineTo(p, GUTTER + SIDE)
    ctx.moveTo(GUTTER, p)
    ctx.lineTo(GUTTER + SIDE, p)
  }
  ctx.stroke()
  ctx.font = '10px ui-monospace, monospace'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#7b887f'
  const spacing = N <= 12 ? 1 : N <= 30 ? 5 : 10
  for (let i = 0; i < N; i++) {
    if (i % spacing && i !== N - 1) continue
    const p = GUTTER + (i + 0.5) * cell
    const label = N <= 26 ? String.fromCharCode(65 + i) : String(i + 1)
    ctx.fillText(label, p, 11)
    ctx.fillText(label, p, CANVAS_SIDE - 9)
    ctx.fillText(String(i + 1), 11, p)
    ctx.fillText(String(i + 1), CANVAS_SIDE - 11, p)
  }
  for (let index = 0; index < cells.length; index++) {
    const value = cells[index]
    if (!value) continue
    const x = GUTTER + ((index % N) + 0.5) * cell,
      y = GUTTER + (Math.floor(index / N) + 0.5) * cell
    const r = cell * 0.395
    const gradient = ctx.createRadialGradient(x - r * 0.3, y - r * 0.4, r * 0.08, x, y, r)
    gradient.addColorStop(0, value === 1 ? '#35483d' : '#ffffff')
    gradient.addColorStop(1, value === 1 ? '#101e17' : '#d7e1d5')
    ctx.fillStyle = gradient
    ctx.shadowColor = '#102c3540'
    ctx.shadowBlur = cell * 0.07
    ctx.shadowOffsetY = cell * 0.04
    ctx.beginPath()
    ctx.arc(x, y, r, 0, Math.PI * 2)
    ctx.fill()
    ctx.shadowBlur = 0
    ctx.shadowOffsetY = 0
    if (index === last) {
      ctx.fillStyle = value === 1 ? '#a8d2a3' : '#437a52'
      ctx.beginPath()
      ctx.arc(x, y, Math.max(1, cell * 0.065), 0, Math.PI * 2)
      ctx.fill()
    }
  }
  for (const [index, color] of [
    [last, '#cfdf93'],
    [cursor, '#e9edce'],
  ] as const) {
    if (index === null) continue
    ctx.strokeStyle = color
    ctx.lineWidth = Math.max(1, cell * 0.025)
    ctx.strokeRect(
      GUTTER + (index % N) * cell + 2,
      GUTTER + Math.floor(index / N) * cell + 2,
      cell - 4,
      cell - 4,
    )
  }
}

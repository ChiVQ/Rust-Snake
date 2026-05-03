import type { GameState, Point } from './types'

const BOARD_BACKGROUND = '#0f172a'
const GRID_COLOR = 'rgba(148, 163, 184, 0.08)'
const FOOD_COLOR = '#f97316'
const SNAKE_HEAD_COLOR = '#4ade80'
const SNAKE_BODY_COLOR = '#22c55e'

function drawCell(
  context: CanvasRenderingContext2D,
  point: Point,
  cellWidth: number,
  cellHeight: number,
  color: string,
) {
  context.fillStyle = color
  context.fillRect(
    point.x * cellWidth + 1,
    point.y * cellHeight + 1,
    cellWidth - 2,
    cellHeight - 2,
  )
}

export function renderBoard(canvas: HTMLCanvasElement, state: GameState) {
  const context = canvas.getContext('2d')

  if (!context) {
    throw new Error('Could not acquire canvas rendering context.')
  }

  const cellWidth = canvas.width / state.board.width
  const cellHeight = canvas.height / state.board.height

  context.clearRect(0, 0, canvas.width, canvas.height)
  context.fillStyle = BOARD_BACKGROUND
  context.fillRect(0, 0, canvas.width, canvas.height)

  context.strokeStyle = GRID_COLOR
  context.lineWidth = 1

  for (let x = 0; x <= state.board.width; x += 1) {
    const drawX = x * cellWidth
    context.beginPath()
    context.moveTo(drawX, 0)
    context.lineTo(drawX, canvas.height)
    context.stroke()
  }

  for (let y = 0; y <= state.board.height; y += 1) {
    const drawY = y * cellHeight
    context.beginPath()
    context.moveTo(0, drawY)
    context.lineTo(canvas.width, drawY)
    context.stroke()
  }

  state.snake.forEach((segment, index) => {
    drawCell(
      context,
      segment,
      cellWidth,
      cellHeight,
      index === 0 ? SNAKE_HEAD_COLOR : SNAKE_BODY_COLOR,
    )
  })

  if (state.food) {
    drawCell(context, state.food, cellWidth, cellHeight, FOOD_COLOR)
  }
}

export type Direction = 'up' | 'down' | 'left' | 'right'
export type GameStatus = 'ready' | 'running' | 'game_over'

export interface Point {
  x: number
  y: number
}

export interface Board {
  width: number
  height: number
}

export interface GameState {
  board: Board
  snake: Point[]
  food: Point | null
  score: number
  status: GameStatus
}

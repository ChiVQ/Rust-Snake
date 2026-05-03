import type { GameStatus } from '../game/types'

const STATUS_LABELS: Record<GameStatus, string> = {
  ready: 'Ready to start',
  running: 'Running',
  game_over: 'Game over',
}

export function setStatus(element: HTMLElement | null, status: GameStatus) {
  if (!element) {
    throw new Error('Status element is missing from the page.')
  }

  element.textContent = STATUS_LABELS[status]
}

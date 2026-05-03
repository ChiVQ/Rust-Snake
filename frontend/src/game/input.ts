import type { Direction } from './types'

const KEY_TO_DIRECTION: Record<string, Direction> = {
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  w: 'up',
  W: 'up',
  s: 'down',
  S: 'down',
  a: 'left',
  A: 'left',
  d: 'right',
  D: 'right',
}

export function registerDirectionInput(
  target: Window,
  onDirection: (direction: Direction) => Promise<void>,
) {
  target.addEventListener('keydown', (event) => {
    const direction = KEY_TO_DIRECTION[event.key]

    if (!direction) {
      return
    }

    event.preventDefault()
    void onDirection(direction)
  })
}

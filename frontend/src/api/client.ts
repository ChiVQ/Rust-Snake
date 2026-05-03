import type { Direction, GameState } from '../game/types'

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    headers: {
      'Content-Type': 'application/json',
      ...(init?.headers ?? {}),
    },
    ...init,
  })

  if (!response.ok) {
    throw new Error(`Request failed with status ${response.status}`)
  }

  return (await response.json()) as T
}

export class SnakeApiClient {
  getState(): Promise<GameState> {
    return request<GameState>('/api/game/state')
  }

  startGame(): Promise<GameState> {
    return request<GameState>('/api/game/start', { method: 'POST' })
  }

  restartGame(): Promise<GameState> {
    return request<GameState>('/api/game/restart', { method: 'POST' })
  }

  tickGame(): Promise<GameState> {
    return request<GameState>('/api/game/tick', { method: 'POST' })
  }

  sendInput(direction: Direction): Promise<GameState> {
    return request<GameState>('/api/game/input', {
      method: 'POST',
      body: JSON.stringify({ direction }),
    })
  }
}

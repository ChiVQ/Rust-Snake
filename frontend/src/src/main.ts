import './style.css'
import { SnakeApiClient } from './api/client'
import { registerDirectionInput } from './game/input'
import { renderBoard } from './game/renderer'
import type { GameState } from './game/types'
import { setScore } from './ui/score'
import { setStatus } from './ui/screen'

document.querySelector<HTMLDivElement>('#app')!.innerHTML = `
  <main class="app-shell">
    <section class="panel">
      <div class="panel-header">
        <div>
          <p class="eyebrow">Rust backend + web frontend</p>
          <h1>Rust Snake</h1>
        </div>
        <div class="actions">
          <button id="start-button" type="button">Start game</button>
          <button id="restart-button" type="button">Restart</button>
        </div>
      </div>

      <div class="status-grid">
        <div class="status-card">
          <span class="label">Status</span>
          <strong id="status-text">Loading...</strong>
        </div>
        <div class="status-card">
          <span class="label">Score</span>
          <strong id="score-text">0</strong>
        </div>
      </div>

      <canvas
        id="game-board"
        width="480"
        height="480"
        aria-label="Snake game board"
      ></canvas>

      <p class="help-text">
        Use the arrow keys or W, A, S, D. The browser UI only renders and sends
        input; the Rust backend owns the game rules.
      </p>
    </section>
  </main>
`

const api = new SnakeApiClient()
const canvas = document.querySelector<HTMLCanvasElement>('#game-board')
const startButton = document.querySelector<HTMLButtonElement>('#start-button')
const restartButton = document.querySelector<HTMLButtonElement>('#restart-button')
const statusText = document.querySelector<HTMLElement>('#status-text')
const scoreText = document.querySelector<HTMLElement>('#score-text')

if (!canvas || !startButton || !restartButton || !statusText || !scoreText) {
  throw new Error('The game UI failed to initialize.')
}

const gameCanvas = canvas
let currentState: GameState | null = null
let tickTimer: number | null = null

function render(state: GameState) {
  currentState = state
  renderBoard(gameCanvas, state)
  setScore(scoreText, state.score)
  setStatus(statusText, state.status)

  if (state.status === 'game_over') {
    stopTickLoop()
  }
}

function stopTickLoop() {
  if (tickTimer !== null) {
    window.clearInterval(tickTimer)
    tickTimer = null
  }
}

function ensureTickLoop() {
  if (tickTimer !== null) {
    return
  }

  tickTimer = window.setInterval(async () => {
    if (!currentState || currentState.status !== 'running') {
      return
    }

    const nextState = await api.tickGame()
    render(nextState)
  }, 160)
}

async function startGame() {
  const state = await api.startGame()
  render(state)
  ensureTickLoop()
}

async function restartGame() {
  const state = await api.restartGame()
  render(state)
  ensureTickLoop()
}

registerDirectionInput(window, async (direction) => {
  if (!currentState || currentState.status !== 'running') {
    return
  }

  const state = await api.sendInput(direction)
  render(state)
})

startButton.addEventListener('click', () => {
  void startGame()
})

restartButton.addEventListener('click', () => {
  void restartGame()
})

void api.getState().then(render)

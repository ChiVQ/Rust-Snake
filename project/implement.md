# Implementation

## Goal

Build the Snake game from zero in small steps, with **tests first for the game rules**, then backend APIs, then the frontend, then packaging.

## Phase 1: Prepare the environment

Install:

1. **Rust** via `rustup`
2. **Node.js LTS**
3. **Git**
4. A code editor such as **VS Code**

Useful checks:

```powershell
rustc --version
cargo --version
node --version
npm --version
git --version
```

## Phase 2: Initialize the Rust backend

From the repository root:

```powershell
New-Item -ItemType Directory -Force backend | Out-Null
Set-Location backend
cargo init --bin .
```

Then add backend dependencies:

```powershell
cargo add axum tokio --features tokio/full
cargo add serde --features derive
cargo add serde_json tower-http tracing tracing-subscriber
```

Recommended backend module split:

```text
backend\
  src\
    main.rs
    api\
      mod.rs
      handlers.rs
      dto.rs
    app\
      mod.rs
      service.rs
    game\
      mod.rs
      board.rs
      engine.rs
      snake.rs
      state.rs
```

## Phase 3: Implement the game engine first

Start with pure domain code before adding any HTTP routes.

Suggested order:

1. Create `Point`, `Direction`, and `Board`
2. Create `Snake` with a starting body and direction
3. Add move logic
4. Add reverse-direction validation
5. Add wall collision detection
6. Add self-collision detection
7. Add food spawning
8. Add score tracking
9. Add reset behavior

Write tests before each rule change.

Example test ideas:

- snake moves one cell forward
- snake cannot reverse directly
- wall collision ends the game
- eating food grows the snake
- food never spawns on the snake body

## Phase 4: Add the backend service layer

Once the engine works, wrap it in an application service.

Responsibilities:

- hold current game state
- expose methods like `start`, `input`, `tick`, `restart`, and `get_state`
- convert internal state into response-friendly shapes

At this stage, keep the state in memory. Do not add a database.

## Phase 5: Add HTTP APIs

Create the first routes:

```text
GET  /api/health
POST /api/game/start
GET  /api/game/state
POST /api/game/input
POST /api/game/tick
POST /api/game/restart
```

Recommended request/response approach:

- define DTOs in `backend\src\api\dto.rs`
- keep HTTP-specific types out of the core game engine
- return JSON for all API calls

Suggested flow:

1. `POST /api/game/start` creates or resets the in-memory game
2. `POST /api/game/input` stores the next direction
3. `POST /api/game/tick` advances one frame
4. `GET /api/game/state` returns board, snake, food, score, and status

This keeps the first version easy to debug.

## Phase 6: Initialize the frontend

Create the frontend app:

```powershell
npm create vite@latest frontend\src -- --template vanilla-ts
```

Then install dependencies:

```powershell
Set-Location frontend\src
npm install
```

Suggested frontend structure:

```text
frontend\
  src\
    package.json
    vite.config.ts
    public\
    src\
      main.ts
      api\
        client.ts
      game\
        renderer.ts
        input.ts
        types.ts
      ui\
        screen.ts
        score.ts
```

## Phase 7: Build the frontend in small pieces

Suggested order:

1. Render a fixed empty board on canvas
2. Fetch and draw the game state from the backend
3. Add score display
4. Add start and restart buttons
5. Add keyboard input
6. Add a timer or loop that calls `tick`
7. Show game-over state

Important rule: do not re-implement the snake rules in the frontend.

## Phase 8: Connect frontend and backend

There are two simple options:

### Option A: HTTP polling

The frontend:

- sends input with `POST /api/game/input`
- advances time with `POST /api/game/tick`
- fetches state with `GET /api/game/state`

This is easiest for a first implementation.

### Option B: WebSocket later

After the HTTP version works, you can switch to WebSocket for smoother updates.

Start with **Option A**.

## Phase 9: Add tests by layer

### Backend unit tests

Focus on:

- movement
- collisions
- food spawning
- scoring
- restart logic

### Backend integration tests

Add tests for:

- health endpoint
- start endpoint
- input endpoint
- tick endpoint
- state endpoint

### Frontend tests

Keep these focused on:

- API client behavior
- state mapping
- rendering helpers when practical

For the first version, prioritize backend tests over frontend tests.

## Phase 10: Serve the built frontend from Rust

After `frontend\src\dist` exists:

1. configure the Rust server to serve static files
2. map `/` to the frontend entry file
3. keep `/api/*` for backend endpoints

This gives a simple release model:

- build the frontend once
- run the Rust server
- access the app from a browser
- package the Rust executable and frontend assets together for Windows

## Suggested implementation order

Use this order and avoid jumping ahead:

1. Rust project init
2. Game engine types
3. Game engine tests
4. Service layer
5. HTTP API
6. Frontend scaffold
7. Canvas renderer
8. Input handling
9. Frontend/backend integration
10. Static file serving
11. Packaging

## Definition of “good first version”

The first complete version should:

- open in a browser
- render a visible board
- respond to keyboard input
- move the snake correctly
- detect collisions
- increase score when food is eaten
- support restart
- pass core backend tests

Do not optimize too early. First make the game correct, then make it cleaner or more advanced.

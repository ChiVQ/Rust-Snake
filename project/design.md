# Design

## Project shape

This project is best treated as a **web frontend plus a separate Rust backend**:

- **Frontend**: a small browser-based UI that renders the Snake board, score, start/restart buttons, and keyboard controls
- **Backend**: a Rust service that owns the game rules, validates moves, updates game state, and exposes APIs for the frontend
- **Windows delivery**: the release can be shipped as a Rust `.exe` that serves the built frontend files, so the app still feels like a single Windows application

This split keeps the game rules in Rust, while the UI stays simple and easy to iterate with HTML, CSS, and TypeScript.

## What to learn first

### Rust concepts that matter for this project

1. **Structs and enums**  
   Use `struct` for game state such as `Snake`, `Board`, and `GameState`. Use `enum` for direction, game status, and API result states.

2. **Ownership and borrowing**  
   The game loop will frequently update state. Rust requires clear rules about who owns the state and whether code reads it (`&T`) or changes it (`&mut T`).

3. **Pattern matching**  
   `match` is useful for direction changes, collision outcomes, and request handling.

4. **Result and error handling**  
   Backend handlers should return explicit errors instead of hiding failures.

5. **Modules**  
   Keep game rules, API types, HTTP handlers, and configuration in separate modules.

6. **Testing**  
   The core snake logic should be pure Rust code with unit tests before any HTTP or frontend work depends on it.

7. **Async basics**  
   The web server will use async Rust, but the actual game engine can stay synchronous and simple.

### Frontend concepts that matter for this project

1. **Canvas rendering**  
   Snake is easiest to render on an HTML `<canvas>` using a grid.

2. **State-driven UI**  
   The frontend should render whatever state it receives from the backend instead of duplicating game rules locally.

3. **Keyboard input**  
   Arrow keys or `W`, `A`, `S`, `D` send input commands to the backend.

4. **HTTP or WebSocket communication**  
   Start with HTTP polling for simplicity, or move to WebSocket if you want smoother real-time updates later.

## Recommended stack

### Backend

- **Rust**
- **Axum** for HTTP APIs
- **Tokio** for async runtime
- **Serde** for JSON request/response types
- **tower-http** for static file serving and common middleware
- **tracing** and `tracing-subscriber` for logging

### Frontend

- **Vite**
- **TypeScript**
- **HTML + CSS**
- **Canvas API**

This is a simple stack with good documentation and fast iteration.

## High-level architecture

## 1. Core game domain

The core domain should not know anything about HTTP, browsers, or JSON.

Suggested Rust types:

- `Point { x, y }`
- `Direction`
- `Snake { body, direction }`
- `Food`
- `Board { width, height }`
- `GameStatus`
- `GameState`
- `GameEngine`

Suggested responsibilities:

- move the snake
- reject invalid reverse-direction input
- detect wall and self collisions
- spawn food in valid cells
- update score
- reset the game

This layer is the most important part to test first.

## 2. Application layer

This layer coordinates the game engine and exposes operations such as:

- create a new game
- read current state
- apply player input
- advance one tick
- restart

This is also the right place to manage IDs if multiple games are supported later.

## 3. API layer

The API layer translates HTTP requests into application commands.

Suggested endpoints:

- `GET /api/health`
- `POST /api/game/start`
- `GET /api/game/state`
- `POST /api/game/input`
- `POST /api/game/tick`
- `POST /api/game/restart`

For a first version, a single in-memory game instance is enough.

## 4. Frontend layer

The frontend should handle:

- start screen
- active game screen
- game over screen
- board rendering
- score display
- key input
- calling backend APIs

Keep backend rules authoritative. The frontend should display state, not decide collisions or food placement.

## Suggested folder layout

This layout fits the existing repository structure while keeping responsibilities clear:

```text
backend\
  Cargo.toml
  src\
    main.rs
    api\
    app\
    game\
    models\
frontend\
  src\
    package.json
    vite.config.ts
    public\
    src\
build\
  scripts\
test\
  integration\
project\
  project.md
  design.md
  implement.md
  run.md
```

## Data flow

1. User presses a key in the frontend
2. Frontend sends the desired direction to the backend
3. Backend validates the direction and updates the game state
4. Frontend fetches or receives the latest state
5. Frontend redraws the board from backend data

## Design rules for this project

- Keep the **game engine pure** and independent from HTTP
- Keep the **frontend thin** and mostly focused on rendering
- Keep one clear source of truth for game state: **the Rust backend**
- Start with **in-memory state**
- Prefer **simple synchronous game rules** and only use async at the server boundary
- Follow **TDD** for the game engine before wiring APIs or UI

## Release model

For local development, run backend and frontend separately.

For release, use the Rust executable to serve the built frontend files from disk. That gives you:

- Rust as the main runtime
- a simple frontend build output
- a Windows-friendly release path

If you later want a more desktop-like wrapper, you can add one after the core game is stable.

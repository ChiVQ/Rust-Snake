# Copilot Instructions

## Project intent

This repository is for building a **Snake game for Windows** from zero with **a Rust backend and a separate web frontend**. The user is learning both Rust and frontend development through the project, so changes should favor clear structure, incremental implementation, and explanations that match the actual codebase.

The current project planning documents in `project\` are the source of truth for the intended architecture and workflow:

- `project\project.md`
- `project\design.md`
- `project\implement.md`
- `project\run.md`

## Intended architecture

- **Backend**: Rust service that owns the game rules and exposes APIs
- **Frontend**: simple web UI rendered with HTML, CSS, and TypeScript
- **Release shape**: Windows `.exe` produced by Rust, serving built frontend assets

Prefer the stack already chosen in the project docs:

- Rust + Axum + Tokio + Serde + tower-http + tracing
- Vite + TypeScript + Canvas API

Keep the architecture split into layers:

1. **Core game domain**: snake movement, collisions, food spawning, scoring, reset
2. **Application/service layer**: coordinates the game engine and current state
3. **API layer**: HTTP handlers and DTOs
4. **Frontend layer**: rendering, input, score, start/restart UI

## Codebase conventions

- Keep the **game engine pure** and independent from HTTP, JSON, and browser concerns
- Keep the **frontend thin**; it should render backend state rather than re-implement game rules
- Keep **Rust backend state as the source of truth**
- Start with a **single in-memory game**
- Prefer **simple synchronous game logic** and use async at the HTTP/server boundary
- Follow **TDD for game rules first**, then wire the backend API, then frontend integration
- Keep HTTP DTOs separate from core domain types
- Do not add a database unless the requirements change

## Expected layout

As the project is implemented, prefer this structure:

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
```

Suggested backend module split:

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

## Implementation priorities

Build in this order unless the user asks otherwise:

1. Initialize the Rust binary project
2. Implement core game types and rules
3. Add backend unit tests for game logic
4. Add the service layer
5. Add HTTP APIs
6. Scaffold the frontend
7. Render the board with canvas
8. Add input handling and score UI
9. Connect frontend to backend
10. Serve built frontend assets from Rust
11. Package for Windows release

For the first version, prefer **HTTP polling** over WebSocket.

## Build, test, and lint commands

These are the target commands for the current repository layout.

### Backend

```powershell
Set-Location backend
cargo run
Set-Location backend
cargo fmt --all
Set-Location backend
cargo clippy --all-targets --all-features -- -D warnings
Set-Location backend
cargo test
Set-Location backend
cargo test snake_moves_forward
Set-Location backend
cargo test game::engine::tests::snake_moves_forward
```

### Frontend

```powershell
Set-Location frontend\src
npm install
Set-Location frontend\src
npm run dev
Set-Location frontend\src
npm run build
```

### Release

```powershell
Set-Location frontend\src
npm run build
Set-Location ..\..
Set-Location backend
cargo build --release
```

Expected executable location after release build:

```text
backend\target\release\rust-snake.exe
```

## API shape to preserve

For the first version, prefer these endpoints:

```text
GET  /api/health
POST /api/game/start
GET  /api/game/state
POST /api/game/input
POST /api/game/tick
POST /api/game/restart
```

## Working style for future Copilot sessions

- Read the docs under `project\` before making structural decisions
- Keep the backend under `backend\` and the Vite app under `frontend\src\`
- When adding logic, preserve the domain/app/API separation
- When explaining changes, keep the explanation accessible to a beginner learning Rust and frontend development
- When tests or commands are referenced, align them with `project\run.md` unless the repository has already evolved beyond that plan

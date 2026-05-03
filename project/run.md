# Run, Build, and Release

These commands match the repository in its current implemented state.

## Local development

## Backend

Run the Rust backend:

```powershell
cargo run
```

The backend listens on:

```text
http://127.0.0.1:3000
```

Format backend code:

```powershell
cargo fmt --all
```

Lint backend code:

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

Run all backend tests:

```powershell
cargo test
```

Run a single backend unit test:

```powershell
cargo test snake_moves_forward
```

Run a single backend API test:

```powershell
cargo test health_endpoint_returns_ok
```

## Frontend

Install frontend dependencies:

```powershell
Set-Location frontend
npm install
```

Run the frontend dev server:

```powershell
npm run dev
```

The Vite dev server proxies `/api` requests to:

```text
http://127.0.0.1:3000
```

Build frontend assets:

```powershell
npm run build
```

Preview the built frontend bundle:

```powershell
npm run preview
```

## Typical local workflow

Use two terminals.

### Terminal 1

```powershell
cargo run
```

### Terminal 2

```powershell
Set-Location frontend
npm install
npm run dev
```

Then open the frontend URL shown by Vite in the browser.

## Integrated local run

After the frontend has been built, the Rust server serves `frontend\dist` directly:

```powershell
Set-Location frontend
npm run build
Set-Location ..
cargo run
```

Then open:

```text
http://127.0.0.1:3000
```

## Build

## Development build

```powershell
cargo build
```

## Release build

```powershell
Set-Location frontend
npm run build
Set-Location ..
cargo build --release
```

Expected release executable:

```text
target\release\rust-snake.exe
```

## Release packaging

For a first Windows release, package:

1. `target\release\rust-snake.exe`
2. `frontend\dist\`

Suggested release folder:

```text
build\
  release\
    rust-snake.exe
    frontend\
      dist\
```

Example PowerShell packaging flow:

```powershell
New-Item -ItemType Directory -Force build\release | Out-Null
Copy-Item target\release\rust-snake.exe build\release\
Copy-Item -Recurse frontend\dist build\release\frontend\
```

## Release checklist

```powershell
cargo fmt --all
cargo test
cargo clippy --all-targets --all-features -- -D warnings
Set-Location frontend
npm run build
Set-Location ..
cargo build --release
```

## Current tooling note

The frontend currently includes `dev`, `build`, and `preview` scripts. Dedicated frontend lint and test scripts have not been added yet, so use the TypeScript production build as the main frontend validation step for now.

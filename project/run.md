# Run, Build, and Release

These commands match the repository in its current implemented state.

## Local development

## Backend

Run the Rust backend:

```powershell
Set-Location backend
cargo run
```

The backend listens on:

```text
http://127.0.0.1:3000
```

Format backend code:

```powershell
Set-Location backend
cargo fmt --all
```

Lint backend code:

```powershell
Set-Location backend
cargo clippy --all-targets --all-features -- -D warnings
```

Run all backend tests:

```powershell
Set-Location backend
cargo test
```

Run a single backend unit test:

```powershell
Set-Location backend
cargo test snake_moves_forward
```

Run a single backend API test:

```powershell
Set-Location backend
cargo test health_endpoint_returns_ok
```

## Frontend

Install frontend dependencies:

```powershell
Set-Location frontend\src
npm install
```

Run the frontend dev server:

```powershell
Set-Location frontend\src
npm run dev
```

The Vite dev server proxies `/api` requests to:

```text
http://127.0.0.1:3000
```

Build frontend assets:

```powershell
Set-Location frontend\src
npm run build
```

Preview the built frontend bundle:

```powershell
Set-Location frontend\src
npm run preview
```

## Typical local workflow

Use two terminals.

### Terminal 1

```powershell
Set-Location backend
cargo run
```

### Terminal 2

```powershell
Set-Location frontend\src
npm install
npm run dev
```

Then open the frontend URL shown by Vite in the browser.

## Integrated local run

After the frontend has been built, the Rust server serves `frontend\src\dist` directly:

```powershell
Set-Location frontend\src
npm run build
Set-Location ..\..
Set-Location backend
cargo run
```

Then open:

```text
http://127.0.0.1:3000
```

## Build

## Development build

```powershell
Set-Location backend
cargo build
```

## Release build

```powershell
Set-Location frontend\src
npm run build
Set-Location ..\..
Set-Location backend
cargo build --release
```

Expected release executable:

```text
backend\target\release\rust-snake.exe
```

## Release packaging

For a first Windows release, package:

1. `backend\target\release\rust-snake.exe`
2. `frontend\src\dist\`

Suggested release folder:

```text
build\
  release\
    rust-snake.exe
    frontend\
      src\
        dist\
```

Example PowerShell packaging flow:

```powershell
New-Item -ItemType Directory -Force build\release | Out-Null
Copy-Item backend\target\release\rust-snake.exe build\release\
Copy-Item -Recurse frontend\src\dist build\release\frontend\src\
```

## Release checklist

```powershell
Set-Location backend
cargo fmt --all
cargo test
cargo clippy --all-targets --all-features -- -D warnings
Set-Location ..\frontend\src
npm run build
Set-Location ..\..
Set-Location backend
cargo build --release
```

## Current tooling note

The frontend currently includes `dev`, `build`, and `preview` scripts. Dedicated frontend lint and test scripts have not been added yet, so use the TypeScript production build as the main frontend validation step for now.

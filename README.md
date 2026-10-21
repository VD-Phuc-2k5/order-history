# Order History

Desktop application built with Next.js, Tauri v2, and Rust.

## Tech Stack

- Frontend: Next.js, React, TypeScript, Tailwind CSS v4
- Desktop: Tauri v2, Rust
- Database: Apache Cassandra
- Database UI: Kassandra
- Dev environment: Nix Flakes
- Code quality: ESLint, Prettier, rustfmt, Clippy
- Git hooks: Husky, lint-staged
- CI: GitHub Actions

## Prerequisites

### Windows — Git Bash

Install:

- [Git for Windows](https://git-scm.com/downloads/win)
- [Node.js 22](https://nodejs.org/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)
- [Docker Desktop](https://www.docker.com/products/docker-desktop/)

Follow the [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows).

### NixOS

Install Nix with Flakes enabled, Git, and Docker with Compose support. The project `flake.nix` provides the development toolchain.

## Setup

### Windows — Git Bash

```bash
git clone <repository-url>
cd order-history
cp .env.example .env
npm ci
```

Ensure Rust and the Windows build prerequisites are installed and available in your terminal.

### NixOS

```bash
git clone <repository-url>
cd order-history
cp .env.example .env
nix develop
npm ci
```

Replace `<repository-url>` with the actual repository URL.

## Run the Application

Inside the project directory, with the required environment active:

```bash
npx tauri dev
```

## Cassandra

Ensure Docker is running, then start Cassandra and Kassandra:

```bash
docker compose up -d
docker compose ps
docker compose logs -f cassandra
```

Open the database UI at <http://localhost:8501>.

Use `cassandra:9042` from containers on the Compose network; use `localhost:9042` from the host.

Stop services:

```bash
docker compose down
```

Delete containers and database data only when intended:

```bash
docker compose down -v
```

## Code Quality

```bash
npm run lint
npm run format
npm run format:check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml
```

`npm run format` modifies files; `format:check` only checks them. Rust commands require Rust and Cargo in the active environment.

## Git Hooks and CI

Husky and lint-staged check matching staged frontend files before commit. GitHub Actions runs frontend lint, formatting, build, Rust formatting, and Clippy checks on pushes and pull requests.

## Environment Variables

Configure local values in `.env`; use `.env.example` to document required variables. Never commit secrets.

## License

To be determined.

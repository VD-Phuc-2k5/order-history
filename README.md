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

On the first run, the app creates an idempotent development catalog when the
`shop` keyspace has no products. The desktop flow includes:

- product and variant browsing;
- Cassandra-backed cart and checkout;
- order history and immutable checkout item snapshots;
- order status, daily revenue, and inventory administration.

The local demo includes role-based login and logout. Passwords are stored as
Argon2 hashes, sessions expire after 12 hours, and authorization is enforced by
the Rust application service before repository access.

Development-only accounts:

- Customer: `customer@phonestore.local` / `Customer@123`
- Administrator: `admin@phonestore.local` / `Admin@123`

Replace these seeded credentials and use a durable session store before a
production deployment. Current sessions are memory-only and are invalidated
when the Tauri backend restarts.

## Application Architecture

Frontend dependencies point inward:

```text
presentation -> application port <- Tauri gateway
                       |
                     domain
```

Rust backend dependencies follow the same boundary:

```text
Tauri commands -> application service -> repository trait <- Cassandra adapter
```

Next.js is statically exported to `out/` for Tauri. Runtime data access goes
through typed Tauri commands to Rust; the frontend does not connect directly to
Cassandra.

## Cassandra

Ensure Docker is running, then start Cassandra and Kassandra:

```bash
docker compose up -d
docker compose ps
docker compose logs -f cassandra
```

Open the database UI at <http://localhost:8501>.

Create or update the local schema with the ordered migration entry point:

```bash
docker compose exec cassandra cqlsh -f /migrations/migrate.cql
```

See `database/README.md` for migration conventions and individual table migrations.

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

`CASSANDRA_HOST` defaults to `127.0.0.1` for the desktop application. The Rust
driver translates the address advertised by the local Docker node back to the
host address. Container-to-container clients should continue using
`cassandra:9042`.

## License

To be determined.

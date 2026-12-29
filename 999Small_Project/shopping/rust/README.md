# Chirper in Laravel for Rust

The Laravel for Rust version of Chirper (crate `laravel-rust` 0.1.3, beta), with React + Inertia + TypeScript + Tailwind pages. It's one of three matching apps in this repo; see the [root README](../README.md) for the others and [SPEC.md](../SPEC.md) for how they line up.

## Where things are

```
src/app.rs                          app configuration, middleware and auth
src/routes/web.rs                   web routes
src/http/handlers/                  chirps, registrations, sessions, welcome
src/http/middleware/                shared Inertia props
src/models/                         User and Chirp, with their factories and ChirpPolicy
database/migrations/                users, sessions, cache, jobs and chirps tables
database/seeders/                   a test user plus four more, two chirps each
resources/js/pages/                 the React pages, shared with php/ and go/
tests/                              feature tests
```

## Running it

You need Rust stable, Node 24 and the Laravel CLI (see the [installation guide](https://laravel.com/rust/docs/installation)). Without the CLI, `cargo run -- <command>` works in place of `laravel <command>`.

```bash
cp .env.example .env && npm install
laravel key:generate && laravel migrate && laravel db:seed
laravel dev            # http://localhost:8000
```

Log in as `test@example.com` / `password`.

## Tests

```bash
cargo test
```

## Docker

The `Dockerfile` builds a production image that runs migrations on start and keeps its SQLite database and a generated app key in `storage/`.

```bash
docker build -t chirper-rust .
docker run -p 8000:8000 -v chirper-rust:/app/storage chirper-rust
```

Then open http://localhost:8000 and register an account; the image doesn't seed any data.

## License

The app code is MIT, like the rest of the repo. [LICENSE.md](LICENSE.md) is the license the Laravel for Rust starter ships with.

# ai docs

- Here is how to set up, build, and run this Laravel for Rust project (see [README.md](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/README.md), [Cargo.toml](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/Cargo.toml), and [package.json](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/package.json)).

### Prerequisites
- **Rust** `>= 1.99` (Rust 2024 edition)
- **Node.js** `^22.18.0 || ^24.11.0 || >=26.0.0` (e.g. Node 24)
- **Laravel CLI** (`laravel`) — optional; `cargo run -- <command>` works in place of `laravel <command>`

---

### 1. First-Time Setup
Create `.env` from [.env.example](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/.env.example) (defaults to SQLite at `storage/app/database.sqlite`), install frontend dependencies, generate an app key, and run migrations:

```bash
cp .env.example .env
npm install
```

With the `laravel` CLI:
```bash
laravel key:generate && laravel migrate && laravel db:seed
```

Or without the `laravel` CLI:
```bash
cargo run -- key:generate && cargo run -- migrate && cargo run -- db:seed
```

---

### 2. Development Mode
Runs the Rust server, queue worker, and Vite dev server concurrently with auto-reload (available at `http://localhost:8000`; seeded account: `test@example.com` / `password`):

```bash
laravel dev
# or directly via npm:
npm run dev
```

You can also run each process individually:
- Server only: `npm run dev:server` (or `cargo run`)
- Queue worker: `npm run dev:queue` (or `cargo run -- queue:work`)
- Vite frontend: `npm run dev:vite`

---

### 3. Production Build & Execute
Build the frontend assets and the release binary:

```bash
npm run build                  # or `npm run build:ssr` for SSR
cargo build --release --locked
```

Run migrations and start the compiled binary:

```bash
./target/release/laravel-rust-chirper migrate --force
./target/release/laravel-rust-chirper
```

---

### 4. Docker Build & Execute
Using the included [Dockerfile](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/Dockerfile) and [docker/start.sh](file:///Users/gy/my_projects/Rust_lang/rust-snippets_gyoung/030_FullStack_dev/Laravel/rust/docker/start.sh):

```bash
docker build -t chirper-rust .
docker run -p 8000:8000 -v chirper-rust:/app/storage chirper-rust
```

---

### 5. Tests & Checks
```bash
cargo test                     # Run test suite
cargo clippy --all-targets     # Rust lint
npm run types:check            # TypeScript typecheck
npm run check                  # Frontend lint/format check
```

<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Contributing

We welcome bug reports and feature ideas as [issues](https://github.com/laravel/rust/issues). This repository doesn't accept pull requests from outside contributors. Instead, once the Laravel team approves an issue, an agent makes the change and opens the pull request. To learn what makes a good issue and what happens after you open one, check out the [contribution guide](CONTRIBUTING.md).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).

# run


### What Was Built

**Database, Model & Seeder**
- [2026_12_29_104500_create_todos_table.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/database/migrations/2026_12_29_104500_create_todos_table.rs) — Creates the `todos` table (`id`, `user_id` foreign key with cascade delete, `title`, `completed` defaulting to `false`, timestamps, and `(user_id, completed)` index).
- [todo.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/models/todo.rs) — Defines `Todo`, `TodoPolicy` (returns `404` via `Access::deny_as_not_found()` for other users' private todos), and `TodoFactory` (with `.completed()` state).
- [user.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/models/user.rs) & [mod.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/models/mod.rs) — Adds `User::todos` (`HasMany<Todo>`) and exports the todo model, policy, and factory.
- [mod.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/database/seeders/mod.rs) — Seeds `test@example.com` / `password` with sample active and completed todos.

**Backend Handlers, Middleware & Routes**
- [handle_inertia_requests.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/middleware/handle_inertia_requests.rs) — Shares `name`, `user`, and `status` props and enables Inertia history encryption.
- [sessions.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/sessions.rs) & [registrations.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/registrations.rs) — Handles registration, login (using 0.7's built-in throttling on `auth.attempt`), and logout with `inertia.clear_history()`.
- [todos.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/todos.rs) — Handles listing (with lenient `?filter=all|active|completed` via `#[laravel::query]` and task counts), creating, editing, and deleting todos.
- [todo_completions.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/todo_completions.rs) & [completed_todos.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/completed_todos.rs) — Focused sub-resource handlers for toggling completion (`POST`/`DELETE /todos/{todo}/completion`) and clearing all completed todos (`DELETE /completed-todos`).
- [web.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/routes/web.rs) & [mod.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/src/http/handlers/mod.rs) — Registers guest-only auth routes and authenticated todo routes.
- [.env](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/.env) & [.env.example](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/.env.example) — Sets `APP_NAME="Todo List"`.

**Frontend (Inertia + React + TypeScript + Tailwind)**
- [Todos/Index.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/pages/Todos/Index.tsx) — Full todo list UI with quick-add form, `All` / `Active` / `Completed` filter tabs with counts, completion toggle, inline editing, deletion, and "Clear completed".
- [Auth/Login.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/pages/Auth/Login.tsx) & [Auth/Register.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/pages/Auth/Register.tsx) — Authentication pages.
- [AppLayout.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/layouts/AppLayout.tsx), [Field.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/components/Field.tsx), [types/index.ts](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/types/index.ts), and [Welcome.tsx](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/resources/js/pages/Welcome.tsx) — Shared layout, form field component, shared Inertia prop types, and updated welcome page navigation.
- [vite.config.ts](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/vite.config.ts) — Ignores `rust/**` during `vp check` so the reference directory remains untouched.

**Tests**
- [tests/auth.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/tests/auth.rs) — 6 feature tests covering registration, unique emails, login, invalid credentials, logout, and guest redirects.
- [tests/todos.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/999Small_Project/todo_list/tests/todos.rs) — 12 feature tests covering auth redirects, per-user isolation, status filtering and fallback, creation, validation, editing, completion toggling, deletion, clearing completed tasks, and cross-user `404` protection.

### Verification

- `cargo test` — **20 passed, 0 failed** (`api`: 1, `auth`: 6, `todos`: 12, `welcome`: 1)
- `cargo clippy --all-targets -- -D warnings` & `cargo fmt --check` — passed cleanly
- `npm run types:check`, `npm run check`, and `npm run build` — passed cleanly
- `cargo run --quiet -- route:list` — verified all web and API routes

### Running Locally

```bash
cargo run -- migrate && cargo run -- db:seed
npm run dev
```

Then open `http://localhost:8000` (seeded account: `test@example.com` / `password`).

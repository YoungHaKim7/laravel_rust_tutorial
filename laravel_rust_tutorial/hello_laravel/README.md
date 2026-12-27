<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

### Root Cause
Homebrew PostgreSQL initializes the cluster with your macOS user role (`gy`) instead of `postgres`, and without the `laravel` database. Both [.env](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/laravel_rust_tutorial/hello_laravel/.env#L16-L17) and [src/config/database.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/laravel_rust_tutorial/hello_laravel/src/config/database.rs#L9-L12) connect using `postgres://postgres@127.0.0.1/laravel`, causing the `role "postgres" does not exist` error on both the HTTP server and queue worker.

### What Was Fixed
1. Created the `postgres` superuser role and `laravel` database in local PostgreSQL:
   ```sql
   CREATE ROLE postgres WITH SUPERUSER LOGIN;
   CREATE DATABASE laravel OWNER postgres;
   ```
2. Ran the 4 pending database migrations (`users`, `sessions`, `cache`, `jobs`) via `migrate`.

### Verification
- `cargo test`: passed ([tests/api.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/laravel_rust_tutorial/hello_laravel/tests/api.rs) and [tests/welcome.rs](file:///Users/gy/my_projects/Rust_lang/laravel_rust_tutorial/laravel_rust_tutorial/hello_laravel/tests/welcome.rs))
- `cargo clippy --all-targets`: passed with no warnings
- `npm run types:check && npm run build`: passed
- `queue:work --stop-when-empty`: connected cleanly to `database:default` with no errors

You can now run `laravel dev` cleanly.

```bash
==> Caveats
==> postgresql@18
This formula has created a default database cluster with:
  initdb --locale=en_US.UTF-8 -E UTF-8 /opt/homebrew/var/postgresql@18

When uninstalling, some dead symlinks are left behind so you may want to run:
  brew cleanup --prune-prefix

If the service fails to start with a "postmaster.pid" lock file error after
an unclean shutdown, and no postgres is running, remove the stale file:
  rm /opt/homebrew/var/postgresql@18/postmaster.pid

To start postgresql@18 now and restart at login:
  brew services start postgresql@18
Or, if you don't want/need a background service you can just run:
  LC_ALL="en_US.UTF-8" /opt/homebrew/opt/postgresql@18/bin/postgres -D /opt/homebrew/var/postgresql@18
```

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

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{completed_todos, registrations, sessions, todo_completions, todos, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/todos", todos::index);
        route.post("/todos", todos::store);
        route.put("/todos/{todo}", todos::update);
        route.delete("/todos/{todo}", todos::destroy);

        route.post("/todos/{todo}/completion", todo_completions::store);
        route.delete("/todos/{todo}/completion", todo_completions::destroy);
        route.delete("/completed-todos", completed_todos::destroy);
    });

    route.fallback(async || laravel::abort(404));
}

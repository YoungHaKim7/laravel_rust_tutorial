use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::todos::{self, TodoFilter, TodoFilters};
use crate::models::{Todo, User};

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TodoFilters>,
) -> laravel::Result<Redirect> {
    user.todos().filter(Todo::completed.eq(true)).delete().await?;

    let target = match filters.filter {
        TodoFilter::Completed => TodoFilter::All,
        filter => filter,
    };

    Ok(todos::redirect_for(target))
}

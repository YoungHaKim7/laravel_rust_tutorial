use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::todos::{self, TodoFilters};
use crate::models::{Todo, TodoPolicy, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut todo: Todo,
    Query(filters): Query<TodoFilters>,
) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::update, &todo).await?;

    update!(todo { completed: true }).await?;

    Ok(todos::redirect_for(filters.filter))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut todo: Todo,
    Query(filters): Query<TodoFilters>,
) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::update, &todo).await?;

    update!(todo { completed: false }).await?;

    Ok(todos::redirect_for(filters.filter))
}

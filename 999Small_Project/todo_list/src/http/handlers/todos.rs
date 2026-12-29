use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Todo, TodoPolicy, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TodoFilter {
    #[default]
    All,
    Active,
    Completed,
}

#[laravel::query]
#[derive(Serialize)]
pub struct TodoFilters {
    #[default]
    pub filter: TodoFilter,
}

#[derive(Serialize)]
pub struct TodoCounts {
    pub total: u64,
    pub active: u64,
    pub completed: u64,
}

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::input(fills = Todo)]
#[validate(authorize(TodoPolicy::update, route))]
pub struct EditTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TodoFilters>,
) -> laravel::Result<Page> {
    let mut query = user.todos();

    match filters.filter {
        TodoFilter::All => {}
        TodoFilter::Active => query = query.filter(Todo::completed.eq(false)),
        TodoFilter::Completed => query = query.filter(Todo::completed.eq(true)),
    }

    let todos = query
        .order_by(Todo::created_at.desc())
        .order_by(Todo::id.desc())
        .get()
        .await?;

    let total = user.todos().count().await?;
    let completed = user.todos().filter(Todo::completed.eq(true)).count().await?;
    let counts = TodoCounts {
        total,
        active: total.saturating_sub(completed),
        completed,
    };

    Ok(inertia::render(
        "Todos/Index",
        props! {
            todos,
            filter => filters.filter,
            counts,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TodoFilters>,
    Valid(input): Valid<NewTodo>,
) -> laravel::Result<Redirect> {
    create!(user.todos() { ..input }).await?;

    let target = match filters.filter {
        TodoFilter::Completed => TodoFilter::All,
        filter => filter,
    };

    Ok(redirect_for(target))
}

pub async fn update(
    mut todo: Todo,
    Query(filters): Query<TodoFilters>,
    Valid(input): Valid<EditTodo>,
) -> laravel::Result<Redirect> {
    update!(todo { ..input }).await?;

    Ok(redirect_for(filters.filter))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    todo: Todo,
    Query(filters): Query<TodoFilters>,
) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::delete, &todo).await?;

    todo.delete().await?;

    Ok(redirect_for(filters.filter))
}

pub fn redirect_for(filter: TodoFilter) -> Redirect {
    match filter {
        TodoFilter::All => redirect!(index),
        filter => redirect!(index).with_query([("filter", filter)]),
    }
}

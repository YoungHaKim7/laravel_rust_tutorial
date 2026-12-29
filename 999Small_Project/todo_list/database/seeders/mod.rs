use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Todo, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let test_user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    create!([
        Todo {
            user: &test_user,
            title: "Explore the Laravel for Rust todo app",
            completed: true,
        },
        Todo {
            user: &test_user,
            title: "Add a new task to the list",
        },
        Todo {
            user: &test_user,
            title: "Filter between active and completed tasks",
        },
    ])
    .await?;

    Ok(())
}

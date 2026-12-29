use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/todos").await.assert_redirect_to("/login");
    app.post("/todos")
        .form([("title", "Buy milk")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_only_see_their_own_todos(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    create!(Todo::factory() { user: &owner, title: "Write Rust tests" }).await?;
    create!(Todo::factory() { user: &stranger, title: "Secret stranger task" }).await?;

    app.get("/todos")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("filter", "all")
        .equals("counts", json!({ "total": 1, "active": 1, "completed": 0 }))
        .has_count("todos", 1)
        .first("todos", |todo| {
            todo.equals("title", "Write Rust tests")
                .equals("completed", false)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn users_can_filter_todos_by_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Todo::factory() { user: &user, title: "Active task" }).await?;
    create!(Todo::factory().completed() { user: &user, title: "Finished task" }).await?;

    let expected_counts = json!({ "total": 2, "active": 1, "completed": 1 });

    app.get("/todos?filter=active")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("filter", "active")
        .equals("counts", &expected_counts)
        .has_count("todos", 1)
        .first("todos", |todo| todo.equals("title", "Active task").etc());

    app.get("/todos?filter=completed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("filter", "completed")
        .equals("counts", &expected_counts)
        .has_count("todos", 1)
        .first("todos", |todo| todo.equals("title", "Finished task").etc());

    app.get("/todos?filter=bogus")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos/Index")
        .equals("filter", "all")
        .has_count("todos", 2);

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/todos")
        .acting_as(&user)
        .form([("title", "Buy coffee beans")])
        .await
        .assert_redirect_to("/todos");

    app.assert_database_has(
        "todos",
        json!({
            "user_id": user.id,
            "title": "Buy coffee beans",
            "completed": false,
        }),
    )
    .await;

    app.post("/todos?filter=active")
        .acting_as(&user)
        .form([("title", "Brew espresso")])
        .await
        .assert_redirect_to("/todos?filter=active");

    app.post("/todos?filter=completed")
        .acting_as(&user)
        .form([("title", "Drink coffee")])
        .await
        .assert_redirect_to("/todos");

    Ok(())
}

#[laravel::test]
async fn todos_require_a_valid_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/todos")
        .acting_as(&user)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    app.post("/todos")
        .acting_as(&user)
        .form([("title", "x".repeat(256).as_str())])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("todos", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_edit_their_own_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let todo = create!(Todo::factory() { user: &user, title: "Original" }).await?;

    app.put(format!("/todos/{}?filter=active", todo.id))
        .acting_as(&user)
        .form([("title", "Updated title")])
        .await
        .assert_redirect_to("/todos?filter=active");

    assert_eq!(Todo::find_or_fail(todo.id).await?.title, "Updated title");

    Ok(())
}

#[laravel::test]
async fn users_cannot_edit_someone_elses_todo(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.put(format!("/todos/{}", todo.id))
        .acting_as(&stranger)
        .form([("title", "Hijacked")])
        .await
        .assert_not_found();

    assert_eq!(Todo::find_or_fail(todo.id).await?.title, todo.title);

    Ok(())
}

#[laravel::test]
async fn users_can_complete_and_reopen_their_own_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let todo = create!(Todo::factory() { user: &user }).await?;

    app.post(format!("/todos/{}/completion?filter=active", todo.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/todos?filter=active");

    assert!(Todo::find_or_fail(todo.id).await?.completed);

    app.delete(format!("/todos/{}/completion?filter=completed", todo.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/todos?filter=completed");

    assert!(!Todo::find_or_fail(todo.id).await?.completed);

    Ok(())
}

#[laravel::test]
async fn users_cannot_toggle_someone_elses_todo(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(format!("/todos/{}/completion", todo.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert!(!Todo::find_or_fail(todo.id).await?.completed);

    let completed = Todo::factory().completed().create().await?;

    app.delete(format!("/todos/{}/completion", completed.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert!(Todo::find_or_fail(completed.id).await?.completed);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_own_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let todo = create!(Todo::factory() { user: &user }).await?;

    app.delete(format!("/todos/{}", todo.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/todos");

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_someone_elses_todo(app: Application) -> laravel::Result<()> {
    let todo = Todo::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.delete(format!("/todos/{}", todo.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.assert_model_exists(&todo).await;

    Ok(())
}

#[laravel::test]
async fn users_can_clear_their_completed_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    let active = create!(Todo::factory() { user: &user, title: "Keep me" }).await?;
    let done = create!(Todo::factory().completed() { user: &user, title: "Remove me" }).await?;
    let stranger_done = create!(Todo::factory().completed() { user: &stranger, title: "Other user done" }).await?;

    app.delete("/completed-todos?filter=completed")
        .acting_as(&user)
        .await
        .assert_redirect_to("/todos");

    app.assert_model_exists(&active).await;
    app.assert_model_missing(&done).await;
    app.assert_model_exists(&stranger_done).await;

    Ok(())
}

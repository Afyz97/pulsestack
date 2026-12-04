use app::models::{Monitor, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_only_see_their_own_projects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Project::factory() { user: &user, name: "Mine" }).await?;
    create!(Project::factory() { name: "Someone else's" }).await?;

    app.get("/projects")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.name", "Mine");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/projects")
        .acting_as(&user)
        .form([("name", "Payments"), ("description", "Checkout and billing APIs")])
        .await
        .assert_redirect();

    app.assert_database_has("projects", json!({ "user_id": user.id, "name": "Payments" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_project_needs_a_short_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long_name = "x".repeat(101);

    app.post("/projects")
        .acting_as(&user)
        .from("/projects")
        .form([("name", long_name.as_str())])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_empty("projects").await;

    Ok(())
}

#[laravel::test]
async fn a_project_page_lists_its_monitors(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let user = User::find_or_fail(project.user_id).await?;
    create!(Monitor::factory() { project: &project, name: "API" }).await?;

    app.get(format!("/projects/{}", project.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Projects/Show")
        .equals("project.name", &project.name)
        .has_count("monitors", 1)
        .equals("monitors.0.name", "API")
        .has("monitors.0.beats");

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_tell_a_project_exists(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let stranger = User::factory().create().await?;
    let url = format!("/projects/{}", project.id);

    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.put(&url)
        .acting_as(&stranger)
        .form([("name", "Hijacked")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();

    app.assert_model_exists(&project).await;
    app.assert_database_missing("projects", json!({ "name": "Hijacked" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn owners_can_rename_and_delete_a_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;
    let owner = User::find_or_fail(project.user_id).await?;
    let monitor = create!(Monitor::factory() { project: &project }).await?;
    let url = format!("/projects/{}", project.id);

    app.put(&url)
        .acting_as(&owner)
        .form([("name", "Renamed")])
        .await
        .assert_redirect();
    app.assert_database_has("projects", json!({ "id": project.id, "name": "Renamed" }))
        .await;

    app.delete(&url).acting_as(&owner).await.assert_redirect_to("/projects");
    app.assert_model_missing(&project).await;
    app.assert_model_missing(&monitor).await;

    Ok(())
}

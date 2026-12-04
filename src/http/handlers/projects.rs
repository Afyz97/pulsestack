pub mod monitors;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::stats;
use crate::models::{Monitor, Project, ProjectPolicy, User};

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct ProjectForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let projects = user
        .projects()
        .with(Project::monitors)
        .order_by(Project::name)
        .order_by(Project::id)
        .get()
        .await?;

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ProjectForm>,
) -> laravel::Result<Redirect> {
    let project = create!(Project { user: &user, ..form }).await?;

    inertia::flash("toast", "Project created.")?;

    Ok(redirect!(show, &project))
}

pub async fn show(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let monitors = project
        .monitors()
        .order_by(Monitor::name)
        .order_by(Monitor::id)
        .get()
        .await?;

    let monitors = stats::monitor_rows(monitors).await?;

    Ok(inertia::render("Projects/Show", props! { project, monitors }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(form): Valid<ProjectForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::update, &project).await?;

    update!(project { ..form }).await?;

    inertia::flash("toast", "Project saved.")?;

    Ok(redirect!(show, &project))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::delete, &project).await?;

    project.delete().await?;

    inertia::flash("toast", "Project deleted.")?;

    Ok(redirect!(index))
}

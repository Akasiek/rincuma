use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::helpers::task_group::TaskGroups;
use crate::http::handlers::tasks::{self, Editor};
use crate::http::time_zone;
use crate::http::unique_name;
use crate::models::User;
use crate::models::project::{Project, ProjectPolicy};
use crate::models::task::Task;

const NAME_TAKEN: &str = "A project with this name already exists.";

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct SaveProject {
    #[validate(required, max_length(255))]
    name: String,
    description: Option<String>,
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    color: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateArchived {
    #[validate(required)]
    archived: bool,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::manage, &project).await?;
    let tasks = Task::cards(Task::newest_first(Task::visible(project.tasks())))
        .get()
        .await?;
    let groups = TaskGroups::new(time_zone::of(&request)).by_due(tasks);

    Ok(inertia::render(
        "projects/Show",
        props! {
            project => project,
            groups => groups,
            task => inertia::lazy(async move || tasks::editing(&user, editor.task).await),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SaveProject>,
) -> laravel::Result<Redirect> {
    let created = db::transaction(async |_| {
        let projects = Project::owned_by(user.id);
        unique_name::ensure_available(&user, projects, &input.name, NAME_TAKEN).await?;
        create!(Project {
            user_id: user.id,
            ..&input
        })
        .await
    })
    .await?;
    inertia::flash("toast", format!("Project “{}” created.", input.name))?;
    // The task form selects the new project right away.
    inertia::flash("created_id", created.id)?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<SaveProject>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::manage, &project).await?;
    db::transaction(async |_| {
        let other_projects = Project::owned_by(user.id).filter(Project::id.ne(project.id));
        unique_name::ensure_available(&user, other_projects, &input.name, NAME_TAKEN).await?;
        update!(project { ..&input }).await
    })
    .await?;
    inertia::flash("toast", format!("Project “{}” updated.", project.name))?;

    Ok(Redirect::back())
}

pub async fn update_archived(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<UpdateArchived>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::manage, &project).await?;
    update!(project {
        archived_at: input.archived.then(laravel::now)
    })
    .await?;
    let change = if input.archived { "archived" } else { "unarchived" };
    inertia::flash("toast", format!("Project “{}” {change}.", project.name))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::manage, &project).await?;
    let message = format!("Project “{}” deleted.", project.name);
    project.delete().await?;
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

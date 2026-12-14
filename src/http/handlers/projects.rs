use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::models::project::{Project, ProjectPolicy};

#[laravel::input]
#[validate(authenticated, form = "create_project")]
pub struct StoreProject {
    #[validate(required, max_length(255))]
    name: String,
}

#[laravel::input]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct UpdateProject {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::name)
        .get()
        .await?;

    Ok(inertia::render("projects/Index", props! { projects => projects }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProject>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        ensure_name_available(&user, &input.name, None).await?;
        create!(Project {
            user_id: user.id,
            name: &input.name
        })
        .await
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<UpdateProject>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        ensure_name_available(&user, &input.name, Some(project.id)).await?;
        update!(project { name: &input.name }).await
    })
    .await?;

    Ok(redirect!(index))
}

/// Locks the owner's row first, so two requests can't both see a free name and save it.
async fn ensure_name_available(user: &User, name: &str, except_id: Option<u64>) -> laravel::Result<()> {
    User::query()
        .filter(User::id.eq(user.id))
        .lock_for_update()
        .first()
        .await?;

    let mut same_name = Project::query()
        .filter(Project::user_id.eq(user.id))
        .filter(db::raw!("lower(btrim(name)) = lower(btrim({name}))"));

    if let Some(id) = except_id {
        same_name = same_name.filter(Project::id.ne(id));
    }

    let taken = same_name.exists().await?;

    if taken {
        invalid!(name => "A project with this name already exists.");
    }

    Ok(())
}

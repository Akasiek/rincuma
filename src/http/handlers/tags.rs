use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::helpers::task_group::TaskGroups;
use crate::http::handlers::tasks::{self, Editor};
use crate::http::time_zone;
use crate::http::unique_name;
use crate::models::User;
use crate::models::tag::{Tag, TagPolicy};
use crate::models::task::Task;

const NAME_TAKEN: &str = "A tag with this name already exists.";

#[laravel::input(fills = Tag)]
#[validate(authenticated)]
pub struct SaveTag {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    color: Option<String>,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    tag: Tag,
    Query(editor): Query<Editor>,
    request: Request,
) -> laravel::Result<Page> {
    user.authorize(TagPolicy::manage, &tag).await?;
    let tasks = Task::cards(Task::newest_first(Task::visible(tag.tasks().query())))
        .get()
        .await?;
    let groups = TaskGroups::new(time_zone::of(&request)).by_due(tasks);

    Ok(inertia::render(
        "tags/Show",
        props! {
            tag => tag,
            groups => groups,
            task => inertia::lazy(async move || tasks::editing(&user, editor.task).await),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SaveTag>,
) -> laravel::Result<Redirect> {
    let created = db::transaction(async |_| {
        let tags = Tag::owned_by(user.id);
        unique_name::ensure_available(&user, tags, &input.name, NAME_TAKEN).await?;
        create!(Tag {
            user_id: user.id,
            ..&input
        })
        .await
    })
    .await?;
    inertia::flash("toast", format!("Tag “{}” created.", input.name))?;
    // The task form selects the new tag right away.
    inertia::flash("created_id", created.id)?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut tag: Tag,
    Valid(input): Valid<SaveTag>,
) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::manage, &tag).await?;
    db::transaction(async |_| {
        let other_tags = Tag::owned_by(user.id).filter(Tag::id.ne(tag.id));
        unique_name::ensure_available(&user, other_tags, &input.name, NAME_TAKEN).await?;
        update!(tag { ..&input }).await
    })
    .await?;
    inertia::flash("toast", format!("Tag “{}” updated.", tag.name))?;

    Ok(Redirect::back())
}

/// The `task_tags` foreign key removes the tag's task links.
pub async fn destroy(Authenticated(user): Authenticated<User>, tag: Tag) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::manage, &tag).await?;
    let message = format!("Tag “{}” deleted.", tag.name);
    tag.delete().await?;
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

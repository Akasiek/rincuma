use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::unique_name;
use crate::models::User;
use crate::models::tag::{Tag, TagPolicy};

const NAME_TAKEN: &str = "A tag with this name already exists.";

#[laravel::input(fills = Tag)]
#[validate(authenticated)]
pub struct SaveTag {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(regex(r"\A#[0-9a-fA-F]{6}\z"))]
    color: Option<String>,
}

pub async fn show(Authenticated(user): Authenticated<User>, tag: Tag) -> laravel::Result<Page> {
    user.authorize(TagPolicy::manage, &tag).await?;

    Ok(inertia::render("tags/Show", props! { tag => tag }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SaveTag>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let tags = Tag::query().filter(Tag::user_id.eq(user.id));
        unique_name::ensure_available(&user, tags, &input.name, NAME_TAKEN).await?;
        create!(Tag {
            user_id: user.id,
            ..&input
        })
        .await
    })
    .await?;
    inertia::flash("toast", format!("Tag “{}” created.", input.name))?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut tag: Tag,
    Valid(input): Valid<SaveTag>,
) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::manage, &tag).await?;
    db::transaction(async |_| {
        let other_tags = Tag::query().filter(Tag::user_id.eq(user.id)).filter(Tag::id.ne(tag.id));
        unique_name::ensure_available(&user, other_tags, &input.name, NAME_TAKEN).await?;
        update!(tag { ..&input }).await
    })
    .await?;
    inertia::flash("toast", format!("Tag “{}” updated.", tag.name))?;

    Ok(Redirect::back())
}

/// #17 removes the tag's task links through the foreign key.
pub async fn destroy(Authenticated(user): Authenticated<User>, tag: Tag) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::manage, &tag).await?;
    let message = format!("Tag “{}” deleted.", tag.name);
    tag.delete().await?;
    inertia::flash("toast", message)?;

    Ok(Redirect::back())
}

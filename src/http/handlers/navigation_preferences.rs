use laravel::db::Json;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;
use crate::models::navigation_preference::NavigationPreference;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSection {
    #[validate(required, one_of("projects", "tags"))]
    section: String,
    #[validate(required)]
    open: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDefaultView {
    #[validate(
        required,
        regex(r"\A(inbox|today|next-seven-days|next-thirty-days|completed|(project|tag):[1-9][0-9]{0,17})\z")
    )]
    view: String,
}

/// Every built-in view exactly once in `order`, and only distinct built-in views in `hidden`.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBuiltInViews {
    #[validate(
        required,
        min_items(5),
        max_items(5),
        distinct,
        each(one_of("inbox", "today", "next-seven-days", "next-thirty-days", "completed"))
    )]
    order: Vec<String>,
    #[serde(default)]
    #[validate(
        distinct,
        each(one_of("inbox", "today", "next-seven-days", "next-thirty-days", "completed"))
    )]
    hidden: Vec<String>,
}

pub async fn update_section(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSection>,
) -> laravel::Result<Redirect> {
    let of_user = NavigationPreference::user_id.eq(user.id);
    let open = Some(form.open);

    if form.section == "projects" {
        NavigationPreference::update_or_create(
            of_user,
            create!(NavigationPreference {
                projects_open: open,
                ..
            }),
        )
        .await?;
    } else {
        NavigationPreference::update_or_create(of_user, create!(NavigationPreference { tags_open: open, .. })).await?;
    }

    Ok(Redirect::back())
}

pub async fn update_default_view(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateDefaultView>,
) -> laravel::Result<Redirect> {
    NavigationPreference::update_or_create(
        NavigationPreference::user_id.eq(user.id),
        create!(NavigationPreference {
            default_view: Some(form.view),
            ..
        }),
    )
    .await?;

    Ok(Redirect::back())
}

pub async fn update_built_in_views(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateBuiltInViews>,
) -> laravel::Result<Redirect> {
    NavigationPreference::update_or_create(
        NavigationPreference::user_id.eq(user.id),
        create!(NavigationPreference {
            built_in_view_order: Some(Json(form.order)),
            hidden_built_in_views: Some(Json(form.hidden)),
            ..
        }),
    )
    .await?;

    Ok(Redirect::back())
}

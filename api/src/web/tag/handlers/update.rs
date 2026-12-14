use axum::{
    Json,
    extract::{Path, State},
};
use garde::Validate;
use jiff::Timestamp;

use crate::{
    app_state::AppState,
    db::Tag,
    web::{
        auth::CurrentUser,
        tag::{
            TagError,
            request::SaveTagRequest,
            response::TagResponse,
            unique_name::{ensure_name_available, name_conflict_or},
        },
    },
};

pub(in crate::web::tag) async fn update(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<i64>,
    Json(mut request): Json<SaveTagRequest>,
) -> Result<Json<TagResponse>, TagError> {
    request.name = request.name.trim().to_owned();
    request.validate().map_err(|_| TagError::bad_request())?;

    let mut db = state.db().clone();
    let mut tag = Tag::get_owned(&mut db, id, user.id)
        .await?
        .ok_or_else(TagError::related_resource_not_found)?;
    ensure_name_available(&mut db, user.id, &request.name, Some(id)).await?;
    let name = request.name.clone();

    let result = toasty::update!(tag {
        name: request.name,
        color: request.color,
        updated_at: Timestamp::now(),
    })
    .exec(&mut db)
    .await;
    if let Err(error) = result {
        return Err(name_conflict_or(&mut db, user.id, &name, Some(id), error).await);
    }

    Ok(Json(tag.into()))
}

#[cfg(test)]
#[path = "../tests/update.rs"]
mod tests;

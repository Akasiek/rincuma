use axum::{Json, extract::State, http::StatusCode};
use garde::Validate;
use jiff::Timestamp;

use crate::{
    app_state::AppState,
    db::Project,
    web::{
        auth::CurrentUser,
        project::{
            ProjectError,
            request::SaveProjectRequest,
            response::ProjectResponse,
            unique_name::{ensure_name_available, name_conflict_or},
        },
    },
};

pub(in crate::web::project) async fn create(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Json(mut request): Json<SaveProjectRequest>,
) -> Result<(StatusCode, Json<ProjectResponse>), ProjectError> {
    request.name = request.name.trim().to_owned();
    request
        .validate()
        .map_err(|_| ProjectError::bad_request())?;

    let now = Timestamp::now();
    let mut db = state.db().clone();
    ensure_name_available(&mut db, user.id, &request.name, None).await?;
    let name = request.name.clone();
    let result = toasty::create!(Project {
        name: request.name,
        description: request.description,
        color: request.color,
        owner_id: user.id,
        created_at: now,
        updated_at: now,
    })
    .exec(&mut db)
    .await;
    let project = match result {
        Ok(project) => project,
        Err(error) => return Err(name_conflict_or(&mut db, user.id, &name, None, error).await),
    };

    Ok((StatusCode::CREATED, Json(project.into())))
}

#[cfg(test)]
#[path = "../tests/create.rs"]
mod tests;

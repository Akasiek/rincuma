use axum::{Json, extract::State, http::StatusCode};

use super::{SaveTagRequest, create};
use crate::{
    db::{Tag, User},
    web::{auth::CurrentUser, tag::TagError, test_support::state_with_user},
};

#[tokio::test]
async fn creates_tag_for_current_user() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let owner_id = user.id;
    let request = SaveTagRequest {
        name: "  Example tag  ".to_owned(),
        color: Some("#3B82F6".to_owned()),
    };

    let (status, Json(response)) =
        create(State(state.clone()), CurrentUser(user), Json(request)).await?;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(response.name, "Example tag");
    assert_eq!(response.color.as_deref(), Some("#3B82F6"));
    assert_eq!(response.owner_id, owner_id);
    assert_eq!(response.created_at, response.updated_at);

    let mut db = state.db().clone();
    let saved = Tag::get_by_id(&mut db, &response.id).await?;
    assert_eq!(saved.name, response.name);
    assert_eq!(saved.color, response.color);
    assert_eq!(saved.owner_id, owner_id);
    Ok(())
}

#[tokio::test]
async fn creates_tag_without_color() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let request = SaveTagRequest {
        name: "Tag".to_owned(),
        color: None,
    };

    let (status, Json(response)) = create(State(state), CurrentUser(user), Json(request)).await?;

    assert_eq!(status, StatusCode::CREATED);
    assert!(response.color.is_none());
    Ok(())
}

#[tokio::test]
async fn rejects_invalid_tag_names_and_colors() -> Result<(), Box<dyn std::error::Error>> {
    for (name, color) in [
        ("  ", None),
        (&"x".repeat(256), None),
        ("Tag", Some("red")),
        ("Tag", Some("#12345G")),
    ] {
        let (state, user) = state_with_user().await?;
        let request = SaveTagRequest {
            name: name.to_owned(),
            color: color.map(str::to_owned),
        };

        let result = create(State(state), CurrentUser(user), Json(request)).await;
        assert!(matches!(result, Err(TagError::BadRequest(_))));
    }
    Ok(())
}

#[tokio::test]
async fn rejects_duplicate_tag_name_ignoring_case() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let owner = User::get_by_id(&mut db, &user.id).await?;
    let request = |name: &str| SaveTagRequest {
        name: name.to_owned(),
        color: None,
    };
    let _ = create(
        State(state.clone()),
        CurrentUser(user),
        Json(request("chore")),
    )
    .await?;

    let result = create(State(state), CurrentUser(owner), Json(request(" Chore "))).await;

    assert!(matches!(result, Err(TagError::Conflict(..))));
    Ok(())
}

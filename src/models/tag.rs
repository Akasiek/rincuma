use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Tag {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Tag {
    /// Whether `user_id` has a tag `id`.
    pub async fn is_owned(user_id: u64, id: u64) -> laravel::Result<bool> {
        Self::query()
            .filter(Self::id.eq(id))
            .filter(Self::user_id.eq(user_id))
            .exists()
            .await
    }
}

pub struct TagPolicy;

#[policy]
impl TagPolicy {
    /// Other users' tags look as if they don't exist.
    pub fn manage(user: &User, tag: &Tag) -> Access {
        if user.id == tag.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

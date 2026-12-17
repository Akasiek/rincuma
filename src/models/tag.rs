use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsToMany, Relation, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::models::task::Task;

#[model]
pub struct Tag {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(table = "task_tags")]
    pub tasks: BelongsToMany<Task>,
}

impl Tag {
    pub fn owned_by(user_id: u64) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user_id))
    }

    /// The tags of `user_id` by name, each counting the tasks that `counted` keeps.
    pub fn listed(user_id: u64, counted: fn(Builder<Task>) -> Builder<Task>) -> Builder<Self> {
        Self::owned_by(user_id)
            .with_count(Self::tasks.query(counted))
            .order_by(Self::name)
    }

    /// Whether `user_id` has a tag `id`.
    pub async fn is_owned(user_id: u64, id: u64) -> laravel::Result<bool> {
        Self::owned_by(user_id).filter(Self::id.eq(id)).exists().await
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

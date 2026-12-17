use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{HasMany, Relation, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::models::task::Task;

#[model]
pub struct Project {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    /// Markdown from the description editor.
    pub description: Option<String>,
    pub color: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub tasks: HasMany<Task>,
}

impl Project {
    pub fn owned_by(user_id: u64) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user_id))
    }

    /// The projects of `user_id` by name, each counting the tasks that `counted` keeps.
    pub fn listed(user_id: u64, counted: fn(Builder<Task>) -> Builder<Task>) -> Builder<Self> {
        Self::owned_by(user_id)
            .with_count(Self::tasks.query(counted))
            .order_by(Self::name)
    }

    /// Whether `user_id` has a project `id` that isn't archived.
    pub async fn is_open(user_id: u64, id: u64) -> laravel::Result<bool> {
        Self::owned_by(user_id)
            .filter(Self::id.eq(id))
            .filter(Self::archived_at.is_null())
            .exists()
            .await
    }
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    /// Other users' projects look as if they don't exist.
    pub fn manage(user: &User, project: &Project) -> Access {
        if user.id == project.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

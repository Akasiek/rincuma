use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::models::project::Project;
use crate::models::tag::Tag;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
    Urgent,
}

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    /// Markdown from the description editor, including the checklist.
    pub description: Option<String>,
    #[default]
    pub priority: Priority,
    pub project_id: Option<u64>,
    pub completed_at: Option<Timestamp>,
    /// Deleted tasks are hidden, and can be restored for a while.
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
    #[belongs_to_many(table = "task_tags")]
    pub tags: BelongsToMany<Tag>,
}

impl Task {
    /// Tasks of `user_id` without a project.
    pub fn in_inbox(user_id: u64) -> Builder<Self> {
        Self::query()
            .filter(Self::user_id.eq(user_id))
            .filter(Self::project_id.is_null())
    }

    pub fn not_deleted(tasks: Builder<Self>) -> Builder<Self> {
        tasks.filter(Self::deleted_at.is_null())
    }

    /// Tasks that are neither completed nor deleted.
    pub fn active(tasks: Builder<Self>) -> Builder<Self> {
        Self::not_deleted(tasks).filter(Self::completed_at.is_null())
    }

    /// The active tasks of a list, newest first, with what their cards show.
    pub fn cards(tasks: Builder<Self>) -> Builder<Self> {
        Self::active(tasks)
            .order_by(Self::created_at.desc())
            .order_by(Self::id.desc())
            .with((Self::project, Self::tags.query(|tags| tags.order_by(Tag::name))))
    }
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    /// Other users' tasks and deleted tasks look as if they don't exist.
    pub fn manage(user: &User, task: &Task) -> Access {
        if user.id == task.user_id && task.deleted_at.is_none() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    /// Restoring checks the deletion itself, so a second Undo gets a message instead of a 404.
    pub fn restore(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

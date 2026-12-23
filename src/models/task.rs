use laravel::auth::{Access, policy};
use laravel::db::{self, Builder};
use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::helpers::due_window::DueWindow;
use crate::models::User;
use crate::models::project::Project;
use crate::models::tag::Tag;
use crate::models::task_series::TaskSeries;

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
    /// A due date with a time. At most one of `due_at` and `due_on` is set.
    pub due_at: Option<Timestamp>,
    /// A due date without a time: the same day in every time zone.
    pub due_on: Option<Date>,
    pub completed_at: Option<Timestamp>,
    /// Deleted tasks are hidden, and can be restored for a while.
    pub deleted_at: Option<Timestamp>,
    /// The Task series this task is an Occurrence of.
    pub series_id: Option<u64>,
    /// The occurrence's slot in its series, which a manually changed due date doesn't move.
    pub scheduled_at: Option<Timestamp>,
    /// The occurrence whose completion created this one.
    pub predecessor_task_id: Option<u64>,
    /// Set once the occurrence is edited, so undoing its predecessor's completion keeps it.
    pub recurrence_modified_at: Option<Timestamp>,
    /// The series that deleting this active occurrence stopped, resumed when the deletion is undone.
    pub stopped_series_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
    #[belongs_to_many(table = "task_tags")]
    pub tags: BelongsToMany<Tag>,
    #[belongs_to]
    pub series: BelongsTo<Option<TaskSeries>>,
}

impl Task {
    pub fn owned_by(user_id: u64) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user_id))
    }

    /// Tasks of `user_id` without a project.
    pub fn in_inbox(user_id: u64) -> Builder<Self> {
        Self::owned_by(user_id).filter(Self::project_id.is_null())
    }

    pub fn not_deleted(tasks: Builder<Self>) -> Builder<Self> {
        tasks.filter(Self::deleted_at.is_null())
    }

    /// Tasks that are neither completed nor deleted.
    pub fn active(tasks: Builder<Self>) -> Builder<Self> {
        Self::not_deleted(tasks).filter(Self::completed_at.is_null())
    }

    /// Non-deleted tasks, with only the latest completed Occurrence of each series.
    pub fn visible(tasks: Builder<Self>) -> Builder<Self> {
        let latest_occurrence = db::raw!(
            "tasks.completed_at is null or tasks.series_id is null or tasks.id = (select max(history.id) \
             from tasks history where history.series_id = tasks.series_id \
             and history.completed_at is not null and history.deleted_at is null)"
        );

        Self::not_deleted(tasks).filter(latest_occurrence)
    }

    pub fn completed(tasks: Builder<Self>) -> Builder<Self> {
        Self::visible(tasks).filter(Self::completed_at.is_not_null())
    }

    /// Tasks due in the window, and active tasks due before it.
    pub fn due_within(tasks: Builder<Self>, window: &DueWindow) -> Builder<Self> {
        let timed = Self::due_at.ge(window.start) & Self::due_at.lt(window.end);
        let dated = Self::due_on.ge(window.from) & Self::due_on.lt(window.before);
        let due_before = Self::due_at.lt(window.start) | Self::due_on.lt(window.from);
        let overdue = Self::completed_at.is_null() & due_before;

        Self::visible(tasks).filter(timed | dated | overdue)
    }

    /// Tasks due at a time from `start` until `end`. Date-only tasks have no time, so they never match.
    pub fn due_at_between(tasks: Builder<Self>, start: Timestamp, end: Timestamp) -> Builder<Self> {
        tasks.filter(Self::due_at.ge(start) & Self::due_at.lt(end))
    }

    /// Date-only tasks due on `day`.
    pub fn due_on_day(tasks: Builder<Self>, day: Date) -> Builder<Self> {
        tasks.filter(Self::due_on.eq(day))
    }

    pub fn newest_first(tasks: Builder<Self>) -> Builder<Self> {
        tasks.order_by(Self::created_at.desc()).order_by(Self::id.desc())
    }

    /// A date-only task counts as the start of its day in `time_zone`, before the timed tasks of that day.
    pub fn soonest_due_first(tasks: Builder<Self>, time_zone: &str) -> Builder<Self> {
        // `due_at` holds UTC without a zone, so the date's local midnight is converted back to UTC.
        let due = db::raw!("coalesce(due_at, (due_on::timestamp at time zone {time_zone}) at time zone 'UTC')");

        tasks.order_by(due).order_by(Self::id)
    }

    /// Loads what task cards show.
    pub fn cards(tasks: Builder<Self>) -> Builder<Self> {
        tasks.with((
            Self::project,
            Self::tags.query(|tags| tags.order_by(Tag::name)),
            Self::series,
        ))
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

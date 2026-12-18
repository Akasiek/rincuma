//! Task writes that keep the task's series consistent. Every write locks the series before
//! the task, so completion, undo, edits and deletion of one series never interleave.

use laravel::db;
use laravel::db::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::DateTime;
use laravel::time::tz::TimeZone;
use laravel::validation::invalid;

use crate::helpers::checklist::uncheck_checklist;
use crate::http::time_zone;
use crate::models::task::Task;
use crate::models::task_series::{RecurrenceRule, SeriesEnd, TaskSeries};

/// Locks the task's series, then the task. `field` names where a conflict shows up.
pub async fn lock(task: &Task, field: &str) -> laravel::Result<(Option<TaskSeries>, Task)> {
    let series = match task.series_id {
        Some(id) => Some(TaskSeries::lock(id).await?),
        None => None,
    };
    let locked = locked_task(task.id).await?.or_abort(404)?;
    if locked.series_id != task.series_id {
        invalid!(field.to_owned() => "This task's repeat changed. Please try again.");
    }

    Ok((series, locked))
}

/// Completes the task. Completing the active occurrence of a series creates the next one.
pub async fn complete_task(task: &Task) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (series, mut task) = lock(task, "completed_at").await?;
        if task.completed_at.is_some() {
            return Ok(());
        }
        advance(&task, series).await?;
        update!(task {
            completed_at: laravel::now()
        })
        .await
    })
    .await
}

/// Reopens the task. Reopening an occurrence removes the untouched next one its completion created.
pub async fn reopen_task(task: &Task) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (series, mut task) = lock(task, "completed_at").await?;
        if task.completed_at.is_none() {
            return Ok(());
        }
        undo_advance(&task, series).await?;
        update!(task { completed_at: None }).await
    })
    .await
}

/// Hides the task. Deleting the active occurrence stops its series.
pub async fn delete_task(task: &Task, deleted_at: Timestamp) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (series, mut task) = lock(task, "deleted_at").await?;
        let stopped_series_id = stop_on_delete(&task, series, deleted_at).await?;
        update!(task {
            deleted_at: deleted_at,
            stopped_series_id: stopped_series_id
        })
        .await
    })
    .await
}

/// Undoes the deletion once `ensure` accepts the locked task, and resumes the series it stopped.
pub async fn restore_task(task: &Task, ensure: impl FnOnce(&Task) -> laravel::Result<()>) -> laravel::Result<()> {
    db::transaction(async |_| {
        let (series, mut task) = lock(task, "deleted_at").await?;
        ensure(&task)?;
        resume_on_restore(&task, series).await?;
        update!(task {
            deleted_at: None,
            stopped_series_id: None
        })
        .await
    })
    .await
}

/// Marks an occurrence the first time an edit changes it, so undoing its predecessor's
/// completion keeps it.
pub async fn mark_edited(task: &mut Task, changed: bool) -> laravel::Result<()> {
    let first_edit = task.series_id.is_some() && task.recurrence_modified_at.is_none();
    if !(first_edit && changed) {
        return Ok(());
    }
    update!(task {
        recurrence_modified_at: laravel::now()
    })
    .await?;

    Ok(())
}

/// Applies the task form's rule. Only the active occurrence's rule can change.
pub async fn apply_rule(
    task: &mut Task,
    series: Option<TaskSeries>,
    rule: Option<&RecurrenceRule>,
    time_zone: &TimeZone,
) -> laravel::Result<()> {
    let Some(rule) = rule else {
        return match series {
            Some(series) if series.is_active_occurrence(task.id) => stop(task, series).await,
            _ => Ok(()),
        };
    };
    let Some(due_at) = task.due_at else {
        invalid!(recurrence => "Set a due time to repeat this task.");
    };

    match series {
        None => start(task, rule, due_at, time_zone).await,
        Some(series) if task.completed_at.is_none() && series.is_active_occurrence(task.id) => {
            change(task, series, rule, due_at, time_zone).await
        }
        Some(_) => invalid!(recurrence => "Only the active occurrence's repeat can be changed."),
    }
}

/// Creates the next occurrence when the active one is completed, unless the series ended.
async fn advance(task: &Task, series: Option<TaskSeries>) -> laravel::Result<()> {
    let Some(mut series) = series.filter(|series| series.is_active_occurrence(task.id)) else {
        return Ok(());
    };
    let Some(next) = next_slot(task, &series)? else {
        return Ok(());
    };
    let successor = create!(Task {
        user_id: task.user_id,
        name: task.name.clone(),
        description: task.description.as_deref().map(uncheck_checklist),
        priority: task.priority,
        project_id: task.project_id,
        due_at: next,
        series_id: series.id,
        scheduled_at: next,
        predecessor_task_id: task.id,
    })
    .await?;
    successor.tags().sync(&tag_ids(task).await?).await?;
    let count = series.occurrence_count + 1;
    update!(series {
        latest_task_id: successor.id,
        occurrence_count: count
    })
    .await?;

    Ok(())
}

/// Undoes a completion: removes the untouched next occurrence it created.
async fn undo_advance(task: &Task, series: Option<TaskSeries>) -> laravel::Result<()> {
    let Some(mut series) = series else {
        return Ok(());
    };
    if series.stopped_at.is_some() {
        invalid!(completed_at => "This task's repeat has been stopped.");
    }
    ensure_latest_completed(task, &series).await?;
    let mut count = series.occurrence_count;
    if let Some(next_id) = series.latest_task_id.filter(|id| *id != task.id) {
        let Some(next) = locked_task(next_id).await? else {
            invalid!(completed_at => "The next occurrence is no longer available.");
        };
        ensure_untouched(task, &next)?;
        // Undo cancels the next occurrence's creation, so it goes for good, unlike a deletion.
        next.delete().await?;
        count -= 1;
    }
    update!(series {
        latest_task_id: task.id,
        occurrence_count: count
    })
    .await?;

    Ok(())
}

/// Deleting the active occurrence stops its series. Returns the stopped series' id.
async fn stop_on_delete(
    task: &Task,
    series: Option<TaskSeries>,
    deleted_at: Timestamp,
) -> laravel::Result<Option<u64>> {
    let active = |series: &TaskSeries| task.completed_at.is_none() && series.is_active_occurrence(task.id);
    let Some(mut series) = series.filter(active) else {
        return Ok(None);
    };
    update!(series { stopped_at: deleted_at }).await?;

    Ok(Some(series.id))
}

/// Undoing the deletion resumes the series it stopped.
async fn resume_on_restore(task: &Task, series: Option<TaskSeries>) -> laravel::Result<()> {
    let Some(stopped_id) = task.stopped_series_id else {
        return Ok(());
    };
    let stopped_by_this_deletion = |series: &TaskSeries| {
        series.id == stopped_id && series.stopped_at == task.deleted_at && series.latest_task_id == Some(task.id)
    };
    let Some(mut series) = series.filter(stopped_by_this_deletion) else {
        invalid!(deleted_at => "This task's repeat changed after the deletion.");
    };
    update!(series { stopped_at: None }).await?;

    Ok(())
}

async fn start(task: &mut Task, rule: &RecurrenceRule, due_at: Timestamp, time_zone: &TimeZone) -> laravel::Result<()> {
    if task.completed_at.is_some() {
        invalid!(recurrence => "Reopen this task before repeating it.");
    }
    let (rule, anchor) = checked(rule, due_at, time_zone)?;
    let series = create!(TaskSeries {
        user_id: task.user_id,
        frequency: rule.frequency,
        interval: rule.interval,
        time_zone: time_zone::name(time_zone),
        anchor: anchor,
        ends: rule.ends,
        ends_on: rule.ends_on,
        ends_after: rule.ends_after,
        weekdays: rule.weekdays.map(Json),
        month_ordinal: rule.month_ordinal,
        month_weekday: rule.month_weekday,
        latest_task_id: task.id,
    })
    .await?;
    update!(task {
        series_id: series.id,
        scheduled_at: due_at,
        predecessor_task_id: None,
        recurrence_modified_at: None,
    })
    .await?;

    Ok(())
}

/// A new rule re-anchors the series at the current due date. An unchanged rule does nothing,
/// even when the due date or the viewer's time zone changed.
async fn change(
    task: &mut Task,
    mut series: TaskSeries,
    rule: &RecurrenceRule,
    due_at: Timestamp,
    time_zone: &TimeZone,
) -> laravel::Result<()> {
    if rule.normalized(series.anchor) == series.rule() {
        return Ok(());
    }
    let count = series.occurrence_count;
    let below_count = rule.ends == SeriesEnd::After && rule.ends_after.is_some_and(|limit| limit < count);
    if below_count {
        invalid!(recurrence => format!("End after at least {count} occurrences, the number already created."));
    }
    let (rule, anchor) = checked(rule, due_at, time_zone)?;
    update!(series {
        frequency: rule.frequency,
        interval: rule.interval,
        time_zone: time_zone::name(time_zone),
        anchor: anchor,
        ends: rule.ends,
        ends_on: rule.ends_on,
        ends_after: rule.ends_after,
        weekdays: rule.weekdays.map(Json),
        month_ordinal: rule.month_ordinal,
        month_weekday: rule.month_weekday,
    })
    .await?;
    update!(task {
        scheduled_at: due_at,
        recurrence_modified_at: laravel::now()
    })
    .await?;

    Ok(())
}

async fn stop(task: &mut Task, mut series: TaskSeries) -> laravel::Result<()> {
    let now = laravel::now();
    update!(series {
        stopped_at: now.clone()
    })
    .await?;
    update!(task {
        series_id: None,
        scheduled_at: None,
        predecessor_task_id: None,
        recurrence_modified_at: now,
    })
    .await?;

    Ok(())
}

/// The rule without fields that don't apply, and its anchor: the due time in the viewer's zone.
fn checked(
    rule: &RecurrenceRule,
    due_at: Timestamp,
    time_zone: &TimeZone,
) -> laravel::Result<(RecurrenceRule, DateTime)> {
    let anchor = due_at.to_zoned_datetime(time_zone.clone()).datetime();
    let rule = rule.normalized(anchor);
    if let Err(message) = rule.schedule(time_zone::name(time_zone), anchor) {
        invalid!(recurrence => message);
    }

    Ok((rule, anchor))
}

/// The next slot after the occurrence's own slot and now, or `None` once the series ends.
fn next_slot(task: &Task, series: &TaskSeries) -> laravel::Result<Option<Timestamp>> {
    let schedule = match series.schedule() {
        Ok(schedule) => schedule,
        Err(message) => invalid!(completed_at => message),
    };
    let scheduled_at = task.scheduled_at.or(task.due_at);
    let next = scheduled_at.map(|slot| schedule.next_after(slot, laravel::now().timestamp(), series.occurrence_count));

    match next {
        Some(Ok(next)) => Ok(next),
        _ => invalid!(completed_at => "This repeat can't be scheduled."),
    }
}

async fn ensure_latest_completed(task: &Task, series: &TaskSeries) -> laravel::Result<()> {
    // Occurrences get growing ids under the series lock, so the highest id is the latest.
    let latest = Task::not_deleted(Task::query())
        .filter(Task::series_id.eq(series.id))
        .filter(Task::completed_at.is_not_null())
        .order_by(Task::id.desc())
        .first()
        .await?;
    if latest.map(|latest| latest.id) != Some(task.id) {
        invalid!(completed_at => "Only the latest completed occurrence can be reopened.");
    }

    Ok(())
}

fn ensure_untouched(task: &Task, next: &Task) -> laravel::Result<()> {
    let still_next = next.series_id == task.series_id && next.predecessor_task_id == Some(task.id);
    if !still_next {
        invalid!(completed_at => "The next occurrence is no longer part of this series.");
    }
    let touched = next.completed_at.is_some() || next.recurrence_modified_at.is_some();
    if touched {
        invalid!(completed_at => "The next occurrence has been changed or completed.");
    }

    Ok(())
}

async fn locked_task(id: u64) -> laravel::Result<Option<Task>> {
    Task::query().filter(Task::id.eq(id)).lock_for_update().first().await
}

pub async fn tag_ids(task: &Task) -> laravel::Result<Vec<u64>> {
    let tags = task.tags().query().get().await?;

    Ok(tags.iter().map(|tag| tag.id).collect())
}

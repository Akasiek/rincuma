use std::collections::HashMap;

use axum::{
    Json,
    extract::{Query, State},
};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde::Deserialize;
use toasty::stmt::{Expr, List, Query as DbQuery};

use crate::{
    app_state::AppState,
    db::{Task, TaskPriority, TaskTag},
    web::{
        auth::CurrentUser,
        list::{Page, PageResponse, SortOrder},
        task::{
            TaskError,
            due::first_day_starting_from,
            history::{latest_completed_ids, visible_occurrences},
            recurrence::attach_recurrence,
            response::TaskResponse,
        },
    },
};

#[derive(Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(super) enum TaskStatus {
    #[default]
    Active,
    Completed,
    Overdue,
    Upcoming,
    All,
}

#[derive(Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(super) enum TaskSort {
    Name,
    DueAt,
    #[default]
    CreatedAt,
    UpdatedAt,
    CompletedAt,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(in crate::web::task) struct ListTasksQuery {
    status: TaskStatus,
    project_id: Option<i64>,
    without_project: bool,
    priority: Option<TaskPriority>,
    tag_id: Option<i64>,
    due_from: Option<Timestamp>,
    due_before: Option<Timestamp>,
    include_overdue: bool,
    /// IANA time zone of the viewer; needed to match date-only Tasks to the due window.
    time_zone: Option<String>,
    sort_by: TaskSort,
    order: SortOrder,
    limit: Option<usize>,
    offset: Option<usize>,
}

pub(in crate::web::task) async fn list(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Query(request): Query<ListTasksQuery>,
) -> Result<Json<PageResponse<TaskResponse>>, TaskError> {
    let page = Page::new(request.limit, request.offset).ok_or_else(TaskError::bad_request)?;
    if !is_valid_query(&request) {
        return Err(TaskError::bad_request());
    }
    let due_days = DueDays::new(&request)?;

    let mut db = state.db().clone();
    let now = Timestamp::now();
    let tagged_task_ids = fetch_task_ids_by_tag(&mut db, request.tag_id).await?;
    if tagged_task_ids.as_ref().is_some_and(Vec::is_empty) {
        return Ok(Json(PageResponse::new(Vec::new(), 0, &page)));
    }

    let latest_completed = if matches!(request.status, TaskStatus::All | TaskStatus::Completed) {
        Some(latest_completed_ids(&mut db, user.id).await?)
    } else {
        None
    };

    let total = filtered_tasks(
        user.id,
        &request,
        tagged_task_ids.as_deref(),
        latest_completed.as_deref(),
        now,
        due_days,
    )
    .count()
    .exec(&mut db)
    .await?;
    let tasks = sorted_tasks(
        filtered_tasks(
            user.id,
            &request,
            tagged_task_ids.as_deref(),
            latest_completed.as_deref(),
            now,
            due_days,
        ),
        request.sort_by,
        request.order,
    )
    .limit(page.limit)
    .offset(page.offset)
    .exec(&mut db)
    .await?;

    let mut tag_ids_by_task = fetch_tag_ids_for_tasks(&mut db, &tasks).await?;
    let mut items: Vec<_> = tasks
        .into_iter()
        .map(|task| {
            let tag_ids = tag_ids_by_task.remove(&task.id).unwrap_or_default();
            TaskResponse::new(task, tag_ids)
        })
        .collect();

    attach_recurrence(&mut db, &mut items).await?;

    Ok(Json(PageResponse::new(items, total, &page)))
}

fn is_valid_query(request: &ListTasksQuery) -> bool {
    let has_invalid_id =
        request.project_id.is_some_and(|id| id <= 0) || request.tag_id.is_some_and(|id| id <= 0);
    let has_empty_due_window = matches!(
        (request.due_from, request.due_before),
        (Some(from), Some(before)) if from >= before
    );
    let has_conflicting_project = request.without_project && request.project_id.is_some();
    let has_overdue_without_start = request.include_overdue && request.due_from.is_none();

    !(has_invalid_id
        || has_empty_due_window
        || has_conflicting_project
        || has_overdue_without_start)
}

async fn fetch_task_ids_by_tag(
    db: &mut toasty::Db,
    tag_id: Option<i64>,
) -> Result<Option<Vec<i64>>, TaskError> {
    let Some(tag_id) = tag_id else {
        return Ok(None);
    };

    let links = TaskTag::filter_by_tag_id(tag_id).exec(db).await?;
    Ok(Some(links.into_iter().map(|link| link.task_id).collect()))
}

fn filtered_tasks(
    owner_id: i64,
    request: &ListTasksQuery,
    tagged_task_ids: Option<&[i64]>,
    latest_completed: Option<&[i64]>,
    now: Timestamp,
    due_days: DueDays,
) -> DbQuery<List<Task>> {
    let mut query = Task::not_deleted().filter(Task::fields().owner_id().eq(owner_id));
    if let Some(latest_completed) = latest_completed {
        query = query.filter(visible_occurrences(latest_completed));
    }
    query = filter_by_status(query, request.status, now);
    query = filter_by_project(query, request);
    if let Some(priority) = request.priority {
        query = query.filter(Task::fields().priority().eq(priority));
    }
    if let Some(tagged_task_ids) = tagged_task_ids {
        query = query.filter(Task::fields().id().in_list(tagged_task_ids));
    }
    filter_by_due_window(query, request, due_days)
}

fn filter_by_status(
    query: DbQuery<List<Task>>,
    status: TaskStatus,
    now: Timestamp,
) -> DbQuery<List<Task>> {
    match status {
        TaskStatus::Active => query.filter(Task::fields().completed_at().is_none()),
        TaskStatus::Completed => query.filter(Task::fields().completed_at().is_some()),
        TaskStatus::Overdue => query
            .filter(Task::fields().completed_at().is_none())
            .filter(Task::fields().due_at().lt(Some(now))),
        TaskStatus::Upcoming => query
            .filter(Task::fields().completed_at().is_none())
            .filter(Task::fields().due_at().gt(Some(now))),
        TaskStatus::All => query,
    }
}

fn filter_by_project(query: DbQuery<List<Task>>, request: &ListTasksQuery) -> DbQuery<List<Task>> {
    if request.without_project {
        return query.filter(Task::fields().project_id().is_none());
    }

    match request.project_id {
        Some(project_id) => query.filter(Task::fields().project_id().eq(project_id)),
        None => query,
    }
}

/// Date-only Tasks match the window when their day starts inside it in the viewer's time zone.
#[derive(Clone, Copy, Default)]
struct DueDays {
    from: Option<Date>,
    before: Option<Date>,
}

impl DueDays {
    fn new(request: &ListTasksQuery) -> Result<Self, TaskError> {
        let Some(name) = request.time_zone.as_deref() else {
            return Ok(Self::default());
        };
        let time_zone = TimeZone::get(name).map_err(|_| TaskError::bad_request())?;
        let day_of = |instant: Option<Timestamp>| {
            instant.and_then(|instant| first_day_starting_from(instant, &time_zone))
        };

        Ok(Self {
            from: day_of(request.due_from),
            before: day_of(request.due_before),
        })
    }
}

/// Keeps tasks due inside the window; with `include_overdue`, also unfinished tasks due before it.
fn filter_by_due_window(
    query: DbQuery<List<Task>>,
    request: &ListTasksQuery,
    due_days: DueDays,
) -> DbQuery<List<Task>> {
    let Some(window) = due_window(request.due_from, request.due_before, due_days) else {
        return query;
    };

    match request.due_from.filter(|_| request.include_overdue) {
        Some(from) => query.filter(window.or(unfinished_due_before(from, due_days.from))),
        None => query.filter(window),
    }
}

fn due_window(
    from: Option<Timestamp>,
    before: Option<Timestamp>,
    due_days: DueDays,
) -> Option<Expr<bool>> {
    let timed = timed_window(from, before)?;
    match date_window(due_days) {
        Some(dated) => Some(timed.or(dated)),
        None => Some(timed),
    }
}

fn timed_window(from: Option<Timestamp>, before: Option<Timestamp>) -> Option<Expr<bool>> {
    let starts = from.map(|from| Task::fields().due_at().ge(Some(from)));
    let ends = before.map(|before| Task::fields().due_at().lt(Some(before)));
    both_or_either(starts, ends)
}

fn date_window(due_days: DueDays) -> Option<Expr<bool>> {
    let starts = due_days
        .from
        .map(|from| Task::fields().due_on().ge(Some(from)));
    let ends = due_days
        .before
        .map(|before| Task::fields().due_on().lt(Some(before)));
    both_or_either(starts, ends)
}

fn both_or_either(starts: Option<Expr<bool>>, ends: Option<Expr<bool>>) -> Option<Expr<bool>> {
    match (starts, ends) {
        (Some(starts), Some(ends)) => Some(starts.and(ends)),
        (starts, ends) => starts.or(ends),
    }
}

fn unfinished_due_before(from: Timestamp, from_day: Option<Date>) -> Expr<bool> {
    let timed_before = Task::fields().due_at().lt(Some(from));
    let due_before = match from_day {
        Some(day) => timed_before.or(Task::fields().due_on().lt(Some(day))),
        None => timed_before,
    };
    Task::fields().completed_at().is_none().and(due_before)
}

fn sorted_tasks(
    query: DbQuery<List<Task>>,
    sort_by: TaskSort,
    order: SortOrder,
) -> DbQuery<List<Task>> {
    match (sort_by, order) {
        (TaskSort::Name, SortOrder::Asc) => {
            query.order_by((Task::fields().name().asc(), Task::fields().id().asc()))
        }
        (TaskSort::Name, SortOrder::Desc) => {
            query.order_by((Task::fields().name().desc(), Task::fields().id().desc()))
        }
        (TaskSort::DueAt, SortOrder::Asc) => query.order_by((
            Task::fields().due_sort_at().asc(),
            Task::fields().id().asc(),
        )),
        (TaskSort::DueAt, SortOrder::Desc) => query.order_by((
            Task::fields().due_sort_at().desc(),
            Task::fields().id().desc(),
        )),
        (TaskSort::CreatedAt, SortOrder::Asc) => {
            query.order_by((Task::fields().created_at().asc(), Task::fields().id().asc()))
        }
        (TaskSort::CreatedAt, SortOrder::Desc) => query.order_by((
            Task::fields().created_at().desc(),
            Task::fields().id().desc(),
        )),
        (TaskSort::UpdatedAt, SortOrder::Asc) => {
            query.order_by((Task::fields().updated_at().asc(), Task::fields().id().asc()))
        }
        (TaskSort::UpdatedAt, SortOrder::Desc) => query.order_by((
            Task::fields().updated_at().desc(),
            Task::fields().id().desc(),
        )),
        (TaskSort::CompletedAt, SortOrder::Asc) => query.order_by((
            Task::fields().completed_at().asc(),
            Task::fields().id().asc(),
        )),
        (TaskSort::CompletedAt, SortOrder::Desc) => query.order_by((
            Task::fields().completed_at().desc(),
            Task::fields().id().desc(),
        )),
    }
}

async fn fetch_tag_ids_for_tasks(
    db: &mut toasty::Db,
    tasks: &[Task],
) -> Result<HashMap<i64, Vec<i64>>, TaskError> {
    let mut tag_ids_by_task = HashMap::new();
    if tasks.is_empty() {
        return Ok(tag_ids_by_task);
    }

    let task_ids: Vec<_> = tasks.iter().map(|task| task.id).collect();
    let links = DbQuery::<List<TaskTag>>::all()
        .filter(TaskTag::fields().task_id().in_list(task_ids))
        .order_by((
            TaskTag::fields().task_id().asc(),
            TaskTag::fields().tag_id().asc(),
        ))
        .exec(db)
        .await?;

    for link in links {
        tag_ids_by_task
            .entry(link.task_id)
            .or_insert_with(Vec::new)
            .push(link.tag_id);
    }

    Ok(tag_ids_by_task)
}

#[cfg(test)]
#[path = "../tests/list.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/recurring_history.rs"]
mod history_tests;

use axum::{
    Json,
    body::Body,
    extract::{Query, State},
    http::{Request, StatusCode, Uri},
};
use jiff::Timestamp;
use tower::ServiceExt;

use super::{ListTasksQuery, TaskSort, TaskStatus, list};
use crate::{
    app_state::AppState,
    db::{Project, Tag, Task, TaskPriority, TaskTag, User},
    web::{
        auth::CurrentUser,
        list::{PageResponse, SortOrder},
        router::get_app_router,
        task::{TaskError, response::TaskResponse},
        test_support::state_with_user,
    },
};

async fn insert_task(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    created_at: Timestamp,
    completed_at: Option<Timestamp>,
    project_id: Option<i64>,
    priority: TaskPriority,
) -> toasty::Result<Task> {
    toasty::create!(Task {
        name: name.to_owned(),
        owner_id,
        created_at,
        updated_at: created_at,
        completed_at,
        project_id,
        priority,
    })
    .exec(db)
    .await
}

async fn insert_due_task(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    due_at: Option<Timestamp>,
    completed_at: Option<Timestamp>,
) -> toasty::Result<Task> {
    let now = Timestamp::now();
    toasty::create!(Task {
        name: name.to_owned(),
        owner_id,
        due_at,
        due_sort_at: due_at,
        completed_at,
        created_at: now,
        updated_at: now,
    })
    .exec(db)
    .await
}

async fn insert_date_only_task(
    db: &mut toasty::Db,
    owner_id: i64,
    name: &str,
    due_on: jiff::civil::Date,
) -> toasty::Result<Task> {
    let now = Timestamp::now();
    toasty::create!(Task {
        name: name.to_owned(),
        owner_id,
        due_on: Some(due_on),
        due_sort_at: crate::web::task::due::due_sort_at(None, Some(due_on)),
        created_at: now,
        updated_at: now,
    })
    .exec(db)
    .await
}

async fn list_for(
    state: &AppState,
    owner_id: i64,
    request: ListTasksQuery,
) -> Result<PageResponse<TaskResponse>, TaskError> {
    let mut db = state.db().clone();
    let user = User::get_by_id(&mut db, &owner_id).await?;
    let Json(response) = list(State(state.clone()), CurrentUser(user), Query(request)).await?;
    Ok(response)
}

#[tokio::test]
async fn lists_only_owned_active_tasks_by_default() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let old = Timestamp::from_second(1)?;
    let new = Timestamp::from_second(2)?;
    let first = insert_task(
        &mut db,
        user.id,
        "First",
        old,
        None,
        None,
        TaskPriority::None,
    )
    .await?;
    let second = insert_task(
        &mut db,
        user.id,
        "Second",
        new,
        None,
        None,
        TaskPriority::High,
    )
    .await?;
    insert_task(
        &mut db,
        user.id,
        "Completed",
        new,
        Some(new),
        None,
        TaskPriority::None,
    )
    .await?;
    let other = toasty::create!(User {
        email: "other@example.com".to_owned(),
        password_hash: "unused".to_owned(),
        created_at: old,
        updated_at: old,
    })
    .exec(&mut db)
    .await?;
    insert_task(
        &mut db,
        other.id,
        "Other",
        new,
        None,
        None,
        TaskPriority::None,
    )
    .await?;

    let response = list_for(&state, user.id, ListTasksQuery::default()).await?;

    assert_eq!(response.total, 2);
    assert_eq!(response.limit, 50);
    assert_eq!(response.offset, 0);
    let ids: Vec<_> = response.items.iter().map(|task| task.id).collect();
    assert_eq!(ids, [second.id, first.id]);
    assert!(response.items.iter().all(|task| task.owner_id == user.id));
    Ok(())
}

#[tokio::test]
async fn filters_overdue_and_upcoming_tasks() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let past = Timestamp::from_second(1)?;
    let future = Timestamp::from_second(4_000_000_000)?;
    let overdue = insert_due_task(&mut db, user.id, "Overdue", Some(past), None).await?;
    let upcoming = insert_due_task(&mut db, user.id, "Future", Some(future), None).await?;
    insert_due_task(&mut db, user.id, "No deadline", None, None).await?;
    insert_due_task(&mut db, user.id, "Completed", Some(past), Some(past)).await?;
    insert_due_task(
        &mut db,
        user.id,
        "Completed future",
        Some(future),
        Some(past),
    )
    .await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::Overdue,
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(response.total, 1);
    assert_eq!(response.items.first().map(|task| task.id), Some(overdue.id));

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::Upcoming,
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(response.total, 1);
    assert_eq!(
        response.items.first().map(|task| task.id),
        Some(upcoming.id)
    );

    let completed = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::Completed,
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(completed.total, 2);

    let unfiltered = list_for(&state, user.id, ListTasksQuery::default()).await?;
    assert_eq!(unfiltered.total, 3);
    Ok(())
}

#[tokio::test]
async fn filters_tasks_and_counts_the_same_scope() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let now = Timestamp::now();
    let project = toasty::create!(Project {
        name: "Project".to_owned(),
        owner_id: user.id,
        created_at: now,
        updated_at: now,
    })
    .exec(&mut db)
    .await?;
    let tag = toasty::create!(Tag {
        name: "Tag".to_owned(),
        owner_id: user.id,
        created_at: now,
        updated_at: now,
    })
    .exec(&mut db)
    .await?;
    let matching = insert_task(
        &mut db,
        user.id,
        "Matching",
        now,
        Some(now),
        Some(project.id),
        TaskPriority::High,
    )
    .await?;
    insert_task(
        &mut db,
        user.id,
        "Active",
        now,
        None,
        Some(project.id),
        TaskPriority::High,
    )
    .await?;
    insert_task(
        &mut db,
        user.id,
        "Other priority",
        now,
        Some(now),
        Some(project.id),
        TaskPriority::Low,
    )
    .await?;
    insert_task(
        &mut db,
        user.id,
        "No project",
        now,
        Some(now),
        None,
        TaskPriority::High,
    )
    .await?;
    toasty::create!(TaskTag {
        task_id: matching.id,
        tag_id: tag.id,
    })
    .exec(&mut db)
    .await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::Completed,
            project_id: Some(project.id),
            priority: Some(TaskPriority::High),
            tag_id: Some(tag.id),
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(response.total, 1);
    assert_eq!(
        response.items.first().map(|task| task.id),
        Some(matching.id)
    );
    assert_eq!(
        response.items.first().map(|task| task.tag_ids.as_slice()),
        Some([tag.id].as_slice())
    );

    let all = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::All,
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(all.total, 4);
    Ok(())
}

#[tokio::test]
async fn sorts_and_paginates_tasks_with_tag_ids() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let old = Timestamp::from_second(1)?;
    let new = Timestamp::from_second(2)?;
    let first = insert_task(
        &mut db,
        user.id,
        "Zulu",
        old,
        None,
        None,
        TaskPriority::None,
    )
    .await?;
    let second = insert_task(
        &mut db,
        user.id,
        "Alpha",
        new,
        None,
        None,
        TaskPriority::None,
    )
    .await?;
    let first_tag = toasty::create!(Tag {
        name: "First".to_owned(),
        owner_id: user.id,
        created_at: old,
        updated_at: old,
    })
    .exec(&mut db)
    .await?;
    let second_tag = toasty::create!(Tag {
        name: "Second".to_owned(),
        owner_id: user.id,
        created_at: old,
        updated_at: old,
    })
    .exec(&mut db)
    .await?;
    for tag_id in [second_tag.id, first_tag.id] {
        toasty::create!(TaskTag {
            task_id: second.id,
            tag_id,
        })
        .exec(&mut db)
        .await?;
    }

    let page = list_for(
        &state,
        user.id,
        ListTasksQuery {
            sort_by: TaskSort::Name,
            order: SortOrder::Asc,
            limit: Some(1),
            offset: Some(0),
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(page.total, 2);
    assert_eq!(page.limit, 1);
    assert_eq!(page.items.first().map(|task| task.id), Some(second.id));
    assert_eq!(
        page.items.first().map(|task| task.tag_ids.as_slice()),
        Some([first_tag.id, second_tag.id].as_slice())
    );

    let next_page = list_for(
        &state,
        user.id,
        ListTasksQuery {
            limit: Some(1),
            offset: Some(1),
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(next_page.items.first().map(|task| task.id), Some(first.id));
    assert_eq!(next_page.offset, 1);
    Ok(())
}

#[tokio::test]
async fn rejects_invalid_page_and_filter_ids() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    for request in [
        ListTasksQuery {
            limit: Some(0),
            ..ListTasksQuery::default()
        },
        ListTasksQuery {
            limit: Some(101),
            ..ListTasksQuery::default()
        },
        ListTasksQuery {
            offset: Some(usize::MAX),
            ..ListTasksQuery::default()
        },
        ListTasksQuery {
            project_id: Some(0),
            ..ListTasksQuery::default()
        },
        ListTasksQuery {
            tag_id: Some(-1),
            ..ListTasksQuery::default()
        },
    ] {
        let result = list_for(&state, user.id, request).await;
        assert!(matches!(result, Err(TaskError::BadRequest(_))));
    }
    Ok(())
}

#[test]
fn parses_list_query_parameters() -> Result<(), Box<dyn std::error::Error>> {
    let uri: Uri = "/tasks?status=completed&project_id=2&priority=high&tag_id=3&sort_by=due_at&order=asc&limit=10&offset=5".parse()?;
    let Query(query) = Query::<ListTasksQuery>::try_from_uri(&uri)?;
    assert!(matches!(query.status, TaskStatus::Completed));
    assert_eq!(query.project_id, Some(2));
    assert_eq!(query.priority, Some(TaskPriority::High));
    assert_eq!(query.tag_id, Some(3));
    assert!(matches!(query.sort_by, TaskSort::DueAt));
    assert!(matches!(query.order, SortOrder::Asc));
    assert_eq!(query.limit, Some(10));
    assert_eq!(query.offset, Some(5));

    let overdue: Uri = "/tasks?status=overdue".parse()?;
    let Query(query) = Query::<ListTasksQuery>::try_from_uri(&overdue)?;
    assert!(matches!(query.status, TaskStatus::Overdue));

    let upcoming: Uri = "/tasks?status=upcoming".parse()?;
    let Query(query) = Query::<ListTasksQuery>::try_from_uri(&upcoming)?;
    assert!(matches!(query.status, TaskStatus::Upcoming));

    let invalid: Uri = "/tasks?status=invalid".parse()?;
    assert!(Query::<ListTasksQuery>::try_from_uri(&invalid).is_err());
    Ok(())
}

#[tokio::test]
async fn list_route_requires_authentication() -> Result<(), Box<dyn std::error::Error>> {
    let (state, _) = state_with_user().await?;
    let request = Request::builder().uri("/tasks").body(Body::empty())?;
    let response = get_app_router(state).oneshot(request).await?;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    Ok(())
}

#[tokio::test]
async fn filters_due_interval_before_counting_and_pagination()
-> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let from: Timestamp = "2026-10-11T22:00:00Z".parse()?;
    let before: Timestamp = "2026-10-18T22:00:00Z".parse()?;
    let first = insert_due_task(&mut db, user.id, "At start", Some(from), None).await?;
    let last_due: Timestamp = "2026-10-18T21:59:59Z".parse()?;
    let last = insert_due_task(&mut db, user.id, "Before end", Some(last_due), None).await?;
    let earlier: Timestamp = "2026-10-11T21:59:59Z".parse()?;
    insert_due_task(&mut db, user.id, "Before start", Some(earlier), None).await?;
    insert_due_task(&mut db, user.id, "At end", Some(before), None).await?;
    insert_due_task(&mut db, user.id, "No date", None, None).await?;
    insert_due_task(&mut db, user.id, "Completed", Some(from), Some(from)).await?;
    let other = toasty::create!(User {
        email: "interval-other@example.com".to_owned(),
        password_hash: "unused".to_owned(),
        created_at: from,
        updated_at: from,
    })
    .exec(&mut db)
    .await?;
    insert_due_task(&mut db, other.id, "Other owner", Some(from), None).await?;

    for (offset, expected_id) in [(0, first.id), (1, last.id)] {
        let response = list_for(
            &state,
            user.id,
            ListTasksQuery {
                due_from: Some(from),
                due_before: Some(before),
                sort_by: TaskSort::DueAt,
                order: SortOrder::Asc,
                limit: Some(1),
                offset: Some(offset),
                ..ListTasksQuery::default()
            },
        )
        .await?;
        assert_eq!(response.total, 2);
        assert_eq!(response.items.len(), 1);
        assert_eq!(
            response.items.first().map(|task| task.id),
            Some(expected_id)
        );
    }

    let all_statuses = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::All,
            due_from: Some(from),
            due_before: Some(before),
            ..ListTasksQuery::default()
        },
    )
    .await?;
    assert_eq!(all_statuses.total, 3);
    Ok(())
}

#[tokio::test]
async fn supports_open_due_intervals() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let start = Timestamp::from_second(100)?;
    let end = Timestamp::from_second(200)?;
    let first = insert_due_task(&mut db, user.id, "First", Some(start), None).await?;
    let second = insert_due_task(&mut db, user.id, "Second", Some(end), None).await?;
    insert_due_task(&mut db, user.id, "Unscheduled", None, None).await?;

    for (due_from, due_before, expected_id) in
        [(Some(end), None, second.id), (None, Some(end), first.id)]
    {
        let response = list_for(
            &state,
            user.id,
            ListTasksQuery {
                due_from,
                due_before,
                ..ListTasksQuery::default()
            },
        )
        .await?;
        assert_eq!(response.total, 1);
        assert_eq!(
            response.items.first().map(|task| task.id),
            Some(expected_id)
        );
    }
    Ok(())
}

#[tokio::test]
async fn rejects_empty_or_reversed_due_intervals() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let from = Timestamp::from_second(200)?;
    for before in [Timestamp::from_second(100)?, from] {
        let result = list_for(
            &state,
            user.id,
            ListTasksQuery {
                due_from: Some(from),
                due_before: Some(before),
                ..ListTasksQuery::default()
            },
        )
        .await;
        assert!(matches!(result, Err(TaskError::BadRequest(_))));
    }
    Ok(())
}

#[test]
fn parses_due_interval_query_parameters() -> Result<(), Box<dyn std::error::Error>> {
    let uri: Uri =
        "/tasks?due_from=2026-10-11T22:00:00Z&due_before=2026-10-18T22:00:00Z".parse()?;
    let Query(query) = Query::<ListTasksQuery>::try_from_uri(&uri)?;
    assert_eq!(query.due_from, Some("2026-10-11T22:00:00Z".parse()?));
    assert_eq!(query.due_before, Some("2026-10-18T22:00:00Z".parse()?));
    let invalid: Uri = "/tasks?due_from=not-a-date".parse()?;
    assert!(Query::<ListTasksQuery>::try_from_uri(&invalid).is_err());
    Ok(())
}

#[tokio::test]
async fn lists_only_tasks_without_project() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let now = Timestamp::now();
    let project = toasty::create!(Project {
        name: "Project".to_owned(),
        owner_id: user.id,
        created_at: now,
        updated_at: now,
    })
    .exec(&mut db)
    .await?;
    let inbox = insert_task(
        &mut db,
        user.id,
        "Inbox",
        now,
        None,
        None,
        TaskPriority::None,
    )
    .await?;
    insert_task(
        &mut db,
        user.id,
        "In project",
        now,
        None,
        Some(project.id),
        TaskPriority::None,
    )
    .await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            without_project: true,
            ..ListTasksQuery::default()
        },
    )
    .await?;

    let ids: Vec<_> = response.items.iter().map(|task| task.id).collect();
    assert_eq!(ids, [inbox.id]);
    Ok(())
}

#[tokio::test]
async fn includes_unfinished_overdue_tasks_before_due_window()
-> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let past = Timestamp::from_second(1)?;
    let window_start = Timestamp::from_second(1_000)?;
    let in_window = Timestamp::from_second(1_500)?;
    let window_end = Timestamp::from_second(2_000)?;
    let overdue = insert_due_task(&mut db, user.id, "Overdue", Some(past), None).await?;
    let due_today = insert_due_task(&mut db, user.id, "Today", Some(in_window), None).await?;
    let completed_today = insert_due_task(
        &mut db,
        user.id,
        "Done today",
        Some(in_window),
        Some(in_window),
    )
    .await?;
    insert_due_task(&mut db, user.id, "Done long ago", Some(past), Some(past)).await?;
    insert_due_task(&mut db, user.id, "Later", Some(window_end), None).await?;
    insert_due_task(&mut db, user.id, "No date", None, None).await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::All,
            due_from: Some(window_start),
            due_before: Some(window_end),
            include_overdue: true,
            sort_by: TaskSort::DueAt,
            order: SortOrder::Asc,
            ..ListTasksQuery::default()
        },
    )
    .await?;

    let ids: Vec<_> = response.items.iter().map(|task| task.id).collect();
    assert_eq!(ids, [overdue.id, due_today.id, completed_today.id]);
    Ok(())
}

#[tokio::test]
async fn sorts_completed_tasks_by_completion_time() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let created = Timestamp::from_second(1)?;
    let earlier = insert_task(
        &mut db,
        user.id,
        "Earlier",
        created,
        Some(Timestamp::from_second(10)?),
        None,
        TaskPriority::None,
    )
    .await?;
    let later = insert_task(
        &mut db,
        user.id,
        "Later",
        created,
        Some(Timestamp::from_second(20)?),
        None,
        TaskPriority::None,
    )
    .await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            status: TaskStatus::Completed,
            sort_by: TaskSort::CompletedAt,
            order: SortOrder::Desc,
            ..ListTasksQuery::default()
        },
    )
    .await?;

    let ids: Vec<_> = response.items.iter().map(|task| task.id).collect();
    assert_eq!(ids, [later.id, earlier.id]);
    Ok(())
}

#[tokio::test]
async fn rejects_conflicting_project_and_overdue_filters() -> Result<(), Box<dyn std::error::Error>>
{
    let (state, user) = state_with_user().await?;
    let invalid_queries = [
        ListTasksQuery {
            without_project: true,
            project_id: Some(1),
            ..ListTasksQuery::default()
        },
        ListTasksQuery {
            include_overdue: true,
            ..ListTasksQuery::default()
        },
    ];

    for request in invalid_queries {
        let result = list_for(&state, user.id, request).await;
        assert!(result.is_err());
    }
    Ok(())
}

#[tokio::test]
async fn lists_date_only_tasks_by_day_in_the_viewer_time_zone()
-> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let mut db = state.db().clone();
    let day = |day| jiff::civil::date(2026, 12, day);
    let overdue_date = insert_date_only_task(&mut db, user.id, "Overdue date", day(14)).await?;
    let overdue_timed = insert_due_task(
        &mut db,
        user.id,
        "Overdue timed",
        Some("2026-12-13T10:00:00Z".parse()?),
        None,
    )
    .await?;
    let today_date = insert_date_only_task(&mut db, user.id, "Today date", day(15)).await?;
    let today_timed = insert_due_task(
        &mut db,
        user.id,
        "Today timed",
        Some("2026-12-15T07:00:00Z".parse()?),
        None,
    )
    .await?;
    insert_date_only_task(&mut db, user.id, "Tomorrow date", day(16)).await?;

    let response = list_for(
        &state,
        user.id,
        ListTasksQuery {
            due_from: Some("2026-12-14T23:00:00Z".parse()?),
            due_before: Some("2026-12-15T23:00:00Z".parse()?),
            include_overdue: true,
            time_zone: Some("Europe/Warsaw".to_owned()),
            sort_by: TaskSort::DueAt,
            order: SortOrder::Asc,
            ..ListTasksQuery::default()
        },
    )
    .await?;

    let ids: Vec<_> = response.items.iter().map(|task| task.id).collect();
    assert_eq!(
        ids,
        [
            overdue_date.id,
            overdue_timed.id,
            today_date.id,
            today_timed.id
        ]
    );
    Ok(())
}

#[tokio::test]
async fn rejects_unknown_time_zone() -> Result<(), Box<dyn std::error::Error>> {
    let (state, user) = state_with_user().await?;
    let result = list_for(
        &state,
        user.id,
        ListTasksQuery {
            time_zone: Some("Mars/Olympus".to_owned()),
            ..ListTasksQuery::default()
        },
    )
    .await;

    assert!(matches!(result, Err(TaskError::BadRequest(_))));
    Ok(())
}

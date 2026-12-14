use jiff::{Timestamp, civil::date, tz::TimeZone};

use super::{due_sort_at, first_day_starting_from};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn timed_tasks_sort_by_due_at() -> TestResult {
    let due_at: Timestamp = "2026-12-15T12:00:00Z".parse()?;

    assert_eq!(due_sort_at(Some(due_at), None), Some(due_at));
    assert_eq!(due_sort_at(None, None), None);
    Ok(())
}

#[test]
fn date_only_tasks_sort_before_their_day_in_every_time_zone() -> TestResult {
    let key = due_sort_at(None, Some(date(2026, 12, 15))).ok_or("missing sort key")?;

    for zone in [
        "Pacific/Kiritimati",
        "Europe/Warsaw",
        "America/New_York",
        "Pacific/Pago_Pago",
    ] {
        let day_start = date(2026, 12, 15)
            .to_zoned(TimeZone::get(zone)?)?
            .timestamp();
        assert!(key < day_start, "{zone}");
    }
    Ok(())
}

#[test]
fn first_day_starting_from_rounds_up_to_the_next_midnight() -> TestResult {
    let warsaw = TimeZone::get("Europe/Warsaw")?;
    let midnight: Timestamp = "2026-12-14T23:00:00Z".parse()?;
    let noon: Timestamp = "2026-12-15T11:00:00Z".parse()?;

    assert_eq!(
        first_day_starting_from(midnight, &warsaw),
        Some(date(2026, 12, 15))
    );
    assert_eq!(
        first_day_starting_from(noon, &warsaw),
        Some(date(2026, 12, 16))
    );
    Ok(())
}

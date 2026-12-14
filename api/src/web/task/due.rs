use jiff::{
    Timestamp, ToSpan,
    civil::Date,
    tz::{self, TimeZone},
};

/// Sort key that keeps date-only Tasks before the timed Tasks of the same day.
///
/// Timed Tasks sort by `due_at`. A date-only Task sorts one second before its day
/// starts in UTC+14, the earliest time zone, so it precedes that day's timed Tasks
/// in every time zone without the server knowing the viewer's zone.
pub(in crate::web::task) fn due_sort_at(
    due_at: Option<Timestamp>,
    due_on: Option<Date>,
) -> Option<Timestamp> {
    due_at.or_else(|| due_on.and_then(earliest_start_of_day))
}

fn earliest_start_of_day(date: Date) -> Option<Timestamp> {
    let start = date.to_zoned(TimeZone::fixed(tz::offset(14))).ok()?;
    start.timestamp().checked_sub(1.second()).ok()
}

/// First calendar day in `time_zone` that starts at or after `instant`.
///
/// A list window `[from, before)` contains the date-only Tasks whose day starts inside it.
pub(super) fn first_day_starting_from(instant: Timestamp, time_zone: &TimeZone) -> Option<Date> {
    let date = instant.to_zoned(time_zone.clone()).date();
    let day_start = date.to_zoned(time_zone.clone()).ok()?.timestamp();
    let starts_before_instant = day_start < instant;

    if starts_before_instant {
        return date.tomorrow().ok();
    }
    Some(date)
}

#[cfg(test)]
#[path = "tests/due.rs"]
mod tests;

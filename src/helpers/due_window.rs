use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;

/// The days a built-in view lists, starting today in the viewer's time zone.
/// Timed tasks fall in `[start, end)`, date-only tasks in `[from, before)`.
pub struct DueWindow {
    pub start: Timestamp,
    pub end: Timestamp,
    pub from: Date,
    pub before: Date,
}

impl DueWindow {
    pub fn days_from_today(time_zone: &TimeZone, days: i64) -> laravel::Result<Self> {
        let from = laravel::now().with_time_zone(time_zone.clone()).date();
        let before = from.checked_add(days.days())?;

        Ok(Self {
            start: from.to_zoned_datetime(time_zone.clone())?.timestamp(),
            end: before.to_zoned_datetime(time_zone.clone())?.timestamp(),
            from,
            before,
        })
    }
}

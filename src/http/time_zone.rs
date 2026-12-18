use laravel::prelude::*;
use laravel::time::tz::TimeZone;

/// The cookie the frontend writes the browser's IANA time zone into.
pub const COOKIE: &str = "time_zone";

/// The viewer's time zone, or UTC when the cookie is missing or names no known zone.
pub fn of(request: &Request) -> TimeZone {
    request
        .cookie(COOKIE)
        .and_then(|name| TimeZone::get(&name).ok())
        .unwrap_or(TimeZone::UTC)
}

/// The zone's IANA name, as PostgreSQL expects it in `at time zone`.
pub fn name(time_zone: &TimeZone) -> &str {
    time_zone.iana_name().unwrap_or("UTC")
}

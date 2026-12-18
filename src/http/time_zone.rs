use std::convert::Infallible;

use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::header::COOKIE as COOKIE_HEADER;
use laravel::axum::http::request::Parts;
use laravel::prelude::*;
use laravel::time::tz::TimeZone;
use percent_encoding::percent_decode_str;

/// The cookie the frontend writes the browser's IANA time zone into.
pub const COOKIE: &str = "time_zone";

/// The viewer's time zone, for handlers whose body `Valid<T>` already reads.
pub struct ViewerTimeZone(pub TimeZone);

impl<S: Send + Sync> FromRequestParts<S> for ViewerTimeZone {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // The frontend writes this cookie unencrypted, so the raw header holds its value, maybe percent-encoded.
        let name = parts
            .headers
            .get_all(COOKIE_HEADER)
            .iter()
            .filter_map(|header| header.to_str().ok())
            .flat_map(|header| header.split(';'))
            .find_map(|pair| pair.trim().strip_prefix(COOKIE)?.strip_prefix('='))
            .map(|value| percent_decode_str(value).decode_utf8_lossy().into_owned());

        Ok(Self(named(name)))
    }
}

/// The viewer's time zone, or UTC when the cookie is missing or names no known zone.
pub fn of(request: &Request) -> TimeZone {
    named(request.cookie(COOKIE))
}

/// The zone's IANA name, as PostgreSQL expects it in `at time zone`.
pub fn name(time_zone: &TimeZone) -> &str {
    time_zone.iana_name().unwrap_or("UTC")
}

fn named(name: Option<String>) -> TimeZone {
    name.and_then(|name| TimeZone::get(&name).ok()).unwrap_or(TimeZone::UTC)
}

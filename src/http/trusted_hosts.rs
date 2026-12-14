use laravel::config::Config;
use laravel::http::MiddlewareConfig;

use crate::config::hosts::Hosts;

/// Answers `TRUSTED_HOSTS` too. Without them, the default stays: `APP_URL`'s host and subdomains.
pub fn trust_configured_hosts(middleware: &mut MiddlewareConfig, config: &Config) {
    let extra_hosts = extra_hosts(config);

    if extra_hosts.is_empty() {
        return;
    }

    // The list replaces the default, so it repeats `APP_URL`'s host and its subdomains.
    let app_host = host_of(&config.app.url);
    let app_hosts = [app_host.to_owned(), format!("*.{app_host}")];

    middleware.trust_hosts(app_hosts.into_iter().chain(extra_hosts));
}

fn extra_hosts(config: &Config) -> Vec<String> {
    config
        .section::<Hosts>()
        .trusted
        .iter()
        .map(|host| host.trim().to_owned())
        .filter(|host| !host.is_empty())
        .collect()
}

/// `https://rincuma.example.com:8443/path` gives `rincuma.example.com`.
fn host_of(url: &str) -> &str {
    let without_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = without_scheme.split('/').next().unwrap_or_default();

    authority.split(':').next().unwrap_or_default()
}

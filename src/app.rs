use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType, Media};
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::http::middleware::log_out_stale_sessions::log_out_stale_sessions;
use crate::http::time_zone;
use crate::http::trusted_hosts::trust_configured_hosts;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_head(|head, _| {
            head.defaults(installable_app());
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            trust_configured_hosts(middleware, config);
            // The frontend writes the time zone cookie, so it can't carry a signature.
            middleware.replace(EncryptCookies::except([time_zone::COOKIE]));
            // Trust a reverse proxy on this host or a Docker network, never a public address.
            middleware.trust_proxies(["127.0.0.0/8", "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"]);
            middleware.web(|web| {
                web.append(log_out_stale_sessions);
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// Icons and colours of the installed app, as in `public/manifest.webmanifest`. The bar colour
/// follows the system colour scheme, not the in-app theme toggle.
fn installable_app() -> Head {
    Head::new()
        .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
        .apple_touch_icon(Icon::new("/icons/apple-touch-icon.png"))
        .manifest("/manifest.webmanifest")
        .theme_color_for(Media::Light, "#fffaf3")
        .theme_color_for(Media::Dark, "#2a273f")
        .meta("apple-mobile-web-app-title", "Rincuma")
}

pub fn create() -> Application {
    configure().create()
}

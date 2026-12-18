use laravel::testing::prelude::*;

const ICONS: [&str; 4] = [
    "/icons/apple-touch-icon.png",
    "/icons/icon-192.png",
    "/icons/icon-512.png",
    "/icons/icon-maskable-512.png",
];

#[laravel::test]
async fn pages_link_the_manifest_and_icons(app: Application) {
    app.get("/login")
        .await
        .assert_head()
        .link("manifest", "/manifest.webmanifest")
        .link("icon", "/favicon.svg")
        .link("apple-touch-icon", "/icons/apple-touch-icon.png")
        .meta("apple-mobile-web-app-title", "Rincuma");
}

#[laravel::test]
async fn the_bar_colour_follows_the_system_scheme(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see_html(r##"name="theme-color" content="#fffaf3" media="(prefers-color-scheme: light)""##)
        .assert_see_html(r##"name="theme-color" content="#2a273f" media="(prefers-color-scheme: dark)""##);
}

#[laravel::test]
async fn guests_get_the_manifest_and_icons(app: Application) {
    let manifest = app.get("/manifest.webmanifest").await;
    manifest
        .assert_ok()
        .assert_header_contains("content-type", "application/manifest+json");
    let body: serde_json::Value = manifest.json();
    assert_eq!(body["name"], "Rincuma");
    assert_eq!(body["start_url"], "/");
    assert_eq!(body["display"], "standalone");

    for icon in ICONS {
        app.get(icon)
            .await
            .assert_ok()
            .assert_header("content-type", "image/png");
    }
    app.get("/favicon.svg").await.assert_ok();
}

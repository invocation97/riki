use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_only_run_scripts_carrying_their_nonce(app: Application) {
    let response = app.get("/setup").await;
    response
        .assert_ok()
        .assert_header_contains("content-security-policy", "script-src 'nonce-")
        .assert_header_contains("content-security-policy", "frame-ancestors 'self'")
        .assert_header("referrer-policy", "same-origin")
        // HSTS only means something over HTTPS.
        .assert_header_missing("strict-transport-security");

    let policy = response.header("content-security-policy").unwrap_or_default();
    let nonce = policy
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .unwrap_or_default();

    assert!(response.text().contains(&format!("nonce=\"{nonce}\"")));
}

#[laravel::test]
async fn the_starter_api_is_gone(app: Application) {
    app.get("/api/version").await.assert_not_found();
}

#[laravel::test]
async fn pages_stay_out_of_search_engines_and_carry_the_app_icons(app: Application) {
    app.get("/setup")
        .await
        .assert_head()
        .meta("robots", "noindex, nofollow")
        .link("icon", "/favicon.svg")
        .link("apple-touch-icon", "/apple-touch-icon.png")
        .link("manifest", "/site.webmanifest");
}

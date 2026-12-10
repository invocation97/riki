use app::actions::two_factor;
use app::models::{Role, User};
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

fn current_code(user: &User) -> laravel::Result<String> {
    let now = laravel::now().timestamp().as_second() as u64;

    Ok(two_factor::totp(SECRET, &user.email)?.generate(now).to_string())
}

async fn enrolled_user() -> laravel::Result<User> {
    User::factory().with_two_factor(SECRET).create().await
}

#[laravel::test]
async fn the_first_visit_leads_to_setup(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login").await.assert_redirect_to("/setup");
    app.get("/setup").await.assert_ok();
}

#[laravel::test]
async fn setup_creates_the_first_admin_once(app: Application) -> laravel::Result<()> {
    app.post("/setup")
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("password", "correct horse battery"),
            ("password_confirmation", "correct horse battery"),
        ])
        .await
        .assert_redirect_to("/two-factor/enroll")
        .assert_authenticated();

    let admin = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("admin");
    assert_eq!(admin.role, Role::Admin);

    app.assert_database_count("folders", 1).await;
    app.assert_database_has("pages", json!({ "title": "Welcome to Riki", "created_by_id": admin.id}))
        .await;

    app.get("/setup").await.assert_not_found();
    app.post("/setup")
        .form([
            ("name", "Mallory"),
            ("email", "mallory@example.com"),
            ("password", "correct horse battery"),
            ("password_confirmation", "correct horse battery"),
        ])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn setup_requires_a_long_password(app: Application) {
    app.post("/setup")
        .from("/setup")
        .form([
            ("name", "Ada"),
            ("email", "ada@example.com"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn a_password_alone_does_not_log_in(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/two-factor-challenge")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failed_logins_are_throttled(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn a_valid_code_completes_the_login(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", current_code(&user)?.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    app.assert_database_has("audit_events", json!({ "actor_id": user.id, "action": "login" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_code_cannot_be_used_twice(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;
    let code = current_code(&user)?;

    for expect_success in [true, false] {
        let login = app
            .post("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await;

        let response = app
            .post("/two-factor-challenge")
            .from("/two-factor-challenge")
            .with_cookies_from(&login)
            .form([("code", code.as_str())])
            .await;

        if expect_success {
            response.assert_authenticated_as(&user);
        } else {
            response.assert_redirect_back_with_errors(&["code"]).assert_guest();
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_is_rejected(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/two-factor-challenge")
        .from("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .with_two_factor(SECRET)
        .with_recovery_codes(&["recovery-code-one"])
        .create()
        .await?;

    for expect_success in [true, false] {
        let login = app
            .post("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await;

        let response = app
            .post("/two-factor-challenge")
            .from("/two-factor-challenge")
            .with_cookies_from(&login)
            .form([("recovery_code", "recovery-code-one")])
            .await;

        if expect_success {
            response.assert_authenticated_as(&user);
        } else {
            response.assert_redirect_back_with_errors(&["code"]).assert_guest();
        }
    }

    Ok(())
}

#[laravel::test]
async fn a_pending_login_expires(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.travel(6.minutes());

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", current_code(&user)?.as_str())])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_challenge_page_needs_a_pending_login(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_without_two_factor_must_enroll(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to("/two-factor/enroll");
    app.get("/two-factor/enroll").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn enrolling_confirms_the_secret_and_issues_recovery_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/two-factor/enroll")
        .acting_as(&user)
        .with_session(json!({ "two_factor": { "pending_secret": SECRET } }))
        .form([("code", current_code(&user)?.as_str())])
        .await
        .assert_redirect_to("/two-factor/recovery-codes")
        .assert_session_present("recovery_codes")
        .assert_session_missing("two_factor.pending_secret");

    // Finishing setup is the account's first sign-in, so it's logged like any other.
    app.assert_database_has("audit_events", json!({ "action": "login", "actor_id": user.id }))
        .await;

    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_confirmed_at.is_some());
    assert_eq!(
        user.two_factor_recovery_codes.as_ref().map(|codes| codes.len()),
        Some(8)
    );

    app.get("/").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn enrolling_rejects_a_wrong_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/two-factor/enroll")
        .from("/two-factor/enroll")
        .acting_as(&user)
        .with_session(json!({ "two_factor": { "pending_secret": SECRET } }))
        .form([("code", "000000")])
        .await
        .assert_redirect_back_with_errors(&["code"]);

    assert!(User::find_or_fail(user.id).await?.two_factor_confirmed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn recovery_codes_are_only_shown_once(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    app.get("/two-factor/recovery-codes")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn logging_out_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = enrolled_user().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

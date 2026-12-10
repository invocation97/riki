use app::actions::audit;
use app::actions::invitations::{self, InvitationError};
use app::mail::TeamInvitation;
use app::models::{AccessLevel, AuditEventAction, Folder, FolderGrant, Invitation, Role, User};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";
const PASSWORD: &str = "correct horse battery";

async fn admin() -> laravel::Result<User> {
    User::factory().admin().with_two_factor(SECRET).create().await
}

async fn member() -> laravel::Result<User> {
    User::factory().with_two_factor(SECRET).create().await
}

async fn invited(email: &str) -> laravel::Result<(Invitation, String)> {
    invitations::invite(&admin().await?, email, Role::Member).await
}

#[laravel::test]
async fn admins_see_the_team_and_open_invitations(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    member().await?;
    Invitation::factory().create().await?;
    Invitation::factory().expired().create().await?;
    Invitation::factory().accepted().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("users/Index")
        // Each invitation factory also creates the user who sent it.
        .has_count("users", 5)
        .each("users", |user| {
            user.has("id")
                .has("name")
                .has("email")
                .has("role")
                .has("has_two_factor")
                .has("folders")
                .has("last_active_at")
                .has("removed_at")
        })
        .has_count("invitations", 2)
        .each("invitations", |invitation| {
            invitation
                .has("id")
                .has("email")
                .has("role")
                .has("expires_at")
                .has("is_expired")
                .has("invited_by")
        });

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_the_team(app: Application) -> laravel::Result<()> {
    let member = member().await?;
    let invitation = Invitation::factory().create().await?;

    app.get("/users").acting_as(&member).await.assert_forbidden();
    app.post("/invitations")
        .acting_as(&member)
        .form([("email", "friend@example.com"), ("role", "admin")])
        .await
        .assert_forbidden();
    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.get("/users").await.assert_redirect_to("/login");

    app.assert_database_count("invitations", 1).await;

    Ok(())
}

#[laravel::test]
async fn inviting_someone_emails_them_a_link(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let mail = mail::fake();

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "Grace@Example.com"), ("role", "member")])
        .await
        .assert_redirect_to("/users");

    let invitation = Invitation::first_where(Invitation::email.eq("grace@example.com"))
        .await?
        .expect("invitation");

    assert_eq!(invitation.role, Role::Member);
    assert_eq!(invitation.invited_by_id, admin.id);
    assert!(invitation.is_pending());

    mail.assert_queued_where::<TeamInvitation>(|queued| {
        let url = &queued.mailable().url;
        let token = url.rsplit('/').next().unwrap_or_default();

        queued.has_to("grace@example.com")
            && url.contains("/join/")
            && invitations::hash_token(token) == invitation.token_hash
            && queued.html().is_some_and(|html| html.contains(url.as_str()))
    });

    Ok(())
}

#[laravel::test]
async fn the_link_is_shown_to_the_admin_once(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let _mail = mail::fake();

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "grace@example.com"), ("role", "admin")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("users/Index")
        .flash("invitation.email", "grace@example.com")
        .has_flash("invitation.url");

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing_flash("invitation");

    Ok(())
}

#[laravel::test]
async fn inviting_again_replaces_the_earlier_link(_app: Application) -> laravel::Result<()> {
    let (_, first) = invited("grace@example.com").await?;
    let (_, second) = invited("grace@example.com").await?;

    assert!(invitations::find_by_token(&first).await?.is_none());
    assert!(invitations::find_by_token(&second).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn people_already_on_the_team_cannot_be_invited(app: Application) -> laravel::Result<()> {
    let existing = member().await?;
    let mail = mail::fake();

    app.post("/invitations")
        .acting_as(&admin().await?)
        .from("/users")
        .form([("email", existing.email.as_str()), ("role", "member")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.assert_database_count("invitations", 0).await;
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_invitation_needs_a_valid_email_and_role(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/invitations")
        .acting_as(&admin)
        .from("/users")
        .form([("email", "not-an-email"), ("role", "member")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/invitations")
        .acting_as(&admin)
        .from("/users")
        .form([("email", "grace@example.com"), ("role", "owner")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    app.assert_database_count("invitations", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_admin_can_revoke_an_invitation(app: Application) -> laravel::Result<()> {
    let (invitation, token) = invited("grace@example.com").await?;

    let admin = admin().await?;

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    app.assert_database_count("invitations", 0).await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "invitation_revoked", "actor_id": admin.id, "subject_id": invitation.id.to_string() }),
    )
    .await;
    app.get(format!("/join/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn accepted_invitations_stay_on_record(app: Application) -> laravel::Result<()> {
    let invitation = Invitation::factory().accepted().create().await?;

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&admin().await?)
        .await
        .assert_not_found();

    app.assert_database_count("invitations", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_invitation_page_asks_for_a_name_and_password(app: Application) -> laravel::Result<()> {
    let (_, token) = invited("grace@example.com").await?;

    app.get(format!("/join/{token}"))
        .await
        .assert_inertia()
        .component("invitations/Accept")
        .equals("email", "grace@example.com")
        .has("action");

    Ok(())
}

#[laravel::test]
async fn accepting_creates_the_account_and_starts_two_factor_setup(app: Application) -> laravel::Result<()> {
    let (invitation, token) = invitations::invite(&admin().await?, "grace@example.com", Role::Admin).await?;

    app.post(format!("/join/{token}"))
        .form([
            ("name", "Grace"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_redirect_to("/two-factor/enroll")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("grace@example.com"))
        .await?
        .expect("user");

    assert_eq!(user.name, "Grace");
    assert_eq!(user.role, Role::Admin);
    assert!(user.email_verified_at.is_some());
    assert!(user.two_factor_confirmed_at.is_none());
    assert!(invitation.fresh().await?.expect("invitation").accepted_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_invitation_works_only_once(app: Application) -> laravel::Result<()> {
    let (invitation, token) = invited("grace@example.com").await?;
    invitations::accept(invitation, "Grace", &PASSWORD.into()).await?;

    app.get(format!("/join/{token}"))
        .await
        .assert_inertia()
        .component("invitations/Unavailable")
        .has("message");

    app.post(format!("/join/{token}"))
        .form([
            ("name", "Mallory"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_inertia()
        .component("invitations/Unavailable");

    app.assert_database_missing("users", json!({ "name": "Mallory" })).await;

    Ok(())
}

#[laravel::test]
async fn an_invitation_expires(app: Application) -> laravel::Result<()> {
    let (invitation, token) = invited("grace@example.com").await?;

    app.travel(8.days());

    app.get(format!("/join/{token}"))
        .await
        .assert_inertia()
        .component("invitations/Unavailable");

    let error = invitations::accept(invitation, "Grace", &PASSWORD.into())
        .await
        .unwrap_err();

    assert!(matches!(
        error.downcast_ref::<InvitationError>(),
        Some(InvitationError::Expired)
    ));
    app.assert_database_missing("users", json!({ "email": "grace@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_link_leads_nowhere(app: Application) {
    app.get("/join/not-a-real-token").await.assert_not_found();
    app.post("/join/not-a-real-token")
        .form([
            ("name", "Mallory"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .await
        .assert_not_found();
}

#[laravel::test]
async fn accepting_needs_a_name_and_a_strong_password(app: Application) -> laravel::Result<()> {
    let (_, token) = invited("grace@example.com").await?;
    let url = format!("/join/{token}");

    app.post(&url)
        .from(&url)
        .form([("name", ""), ("password", "short"), ("password_confirmation", "short")])
        .await
        .assert_redirect_back_with_errors(&["name", "password"]);

    app.assert_database_missing("users", json!({ "email": "grace@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_read_the_audit_log(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let _mail = mail::fake();

    app.post("/invitations")
        .acting_as(&admin)
        .form([("email", "new@example.com"), ("role", "member")])
        .await
        .assert_redirect();

    app.get("/audit-events")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("audit_events/Index")
        .has_count("events.data", 1)
        .equals("total", 1)
        .equals("events.data.0.action", "user_invited")
        .equals("events.data.0.what", "Sent invitation")
        .equals("events.data.0.actor", admin.name.as_str())
        .equals("events.data.0.subject", "new@example.com");

    app.get("/audit-events")
        .acting_as(&member().await?)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_admin_changes_someone_elses_role(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = member().await?;

    app.put(format!("/users/{}", member.id))
        .acting_as(&admin)
        .form([("role", "admin")])
        .await
        .assert_redirect_to("/users");
    assert!(User::find_or_fail(member.id).await?.is_admin());

    // Nobody changes their own role, so the team can't lose its last admin by accident.
    app.put(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .from("/users")
        .form([("role", "member")])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    // Members don't change roles at all.
    app.put(format!("/users/{}", admin.id))
        .acting_as(&self::member().await?)
        .form([("role", "member")])
        .await
        .assert_forbidden();

    app.assert_database_has(
        "audit_events",
        json!({ "action": "role_changed", "actor_id": admin.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_audit_log_filters_by_kind_person_and_text(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let other = admin_named("Other admin").await?;
    let _mail = mail::fake();

    for (who, email) in [(&admin, "first@example.com"), (&other, "second@example.com")] {
        app.post("/invitations")
            .acting_as(who)
            .form([("email", email), ("role", "member")])
            .await
            .assert_redirect();
    }

    app.get(format!("/audit-events?actor={}", other.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("events.data", 1)
        .equals("events.data.0.subject", "second@example.com");
    app.get("/audit-events?q=first")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("events.data", 1)
        .equals("events.data.0.subject", "first@example.com");
    app.get("/audit-events?kind=logins")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("events.data", 0);

    let export = app.get("/audit-exports?kind=access").acting_as(&admin).await;
    export.assert_ok();
    let csv = export.text();
    assert!(csv.starts_with("When (UTC),Who,Event,On,Detail,IP"));
    assert!(csv.contains("\"Sent invitation\",\"first@example.com\""));
    assert!(csv.contains("second@example.com"));

    Ok(())
}

async fn admin_named(name: &str) -> laravel::Result<User> {
    let name = name.to_owned();

    User::factory()
        .admin()
        .with_two_factor(SECRET)
        .state(move |user, _| user.name(&name))
        .create()
        .await
}

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.0/8")
        .create()
}

#[laravel::test(app = behind_a_proxy)]
async fn the_audit_log_records_the_address_behind_a_trusted_proxy(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    app.post("/invitations")
        .acting_as(&admin().await?)
        .with_ip([10, 0, 0, 2])
        .header("x-forwarded-for", "203.0.113.7")
        .form([("email", "new@example.com"), ("role", "member")])
        .await
        .assert_redirect();

    app.assert_database_has("audit_events", json!({ "action": "user_invited", "ip": "203.0.113.7" }))
        .await;

    Ok(())
}

const REMOVED: &str = "Your access to Riki was removed. Ask an admin if you need it back.";

#[laravel::test]
async fn removing_someone_signs_them_out_and_unshares_their_folders(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = member().await?;
    let folder = Folder::factory().create().await?;
    create!(FolderGrant {
        folder_id: folder.id,
        user_id: member.id,
        level: AccessLevel::Editor
    })
    .await?;

    app.post(format!("/users/{}/removal", member.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    assert!(User::find_or_fail(member.id).await?.removed_at.is_some());
    app.assert_database_missing("folder_grants", json!({ "user_id": member.id }))
        .await;
    app.assert_database_has(
        "audit_events",
        json!({ "action": "user_removed", "actor_id": admin.id, "subject_id": member.id.to_string() }),
    )
    .await;

    // A session they already had ends on their next request, and the password alone no longer works.
    app.get("/")
        .acting_as(&User::find_or_fail(member.id).await?)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", REMOVED)
        .assert_guest();
    app.post("/login")
        .from("/login")
        .form([("email", member.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.get(format!("/folders/{}", folder.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("access.candidates", 0);

    Ok(())
}

#[laravel::test]
async fn a_login_halfway_through_ends_when_access_is_removed(app: Application) -> laravel::Result<()> {
    let mut member = member().await?;

    let login = app
        .post("/login")
        .form([("email", member.email.as_str()), ("password", "password")])
        .await;
    update!(member {
        removed_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn restoring_access_lets_them_sign_in_again(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let mut member = member().await?;
    update!(member {
        removed_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.delete(format!("/users/{}/removal", member.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    assert!(User::find_or_fail(member.id).await?.removed_at.is_none());
    app.assert_database_has(
        "audit_events",
        json!({ "action": "user_restored", "actor_id": admin.id }),
    )
    .await;
    app.get("/")
        .acting_as(&User::find_or_fail(member.id).await?)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn only_admins_remove_access_and_never_their_own(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = member().await?;

    app.post(format!("/users/{}/removal", admin.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/users/{}/removal", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();

    assert!(User::find_or_fail(admin.id).await?.removed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn someone_removed_is_restored_rather_than_invited(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let mut member = member().await?;
    update!(member {
        removed_at: Some(laravel::now().timestamp())
    })
    .await?;

    app.post("/invitations")
        .acting_as(&admin().await?)
        .from("/users")
        .form([("email", member.email.as_str()), ("role", "member")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn the_export_never_hands_a_spreadsheet_a_formula(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    audit::record(
        &admin,
        AuditEventAction::UserInvited,
        ("invitation", "1".into()),
        json!({ "email": "\t=HYPERLINK(\"https://evil.test\")" }),
        None,
    )
    .await?;

    let csv = app.get("/audit-exports").acting_as(&admin).await.text();

    assert!(csv.contains("\"'\t=HYPERLINK(\"\"https://evil.test\"\")\""));

    Ok(())
}

#[laravel::test]
async fn the_audit_log_shows_the_newest_events_first_and_counts_them_all(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    for number in 0..60 {
        audit::record(
            &admin,
            AuditEventAction::UserInvited,
            ("invitation", number.to_string()),
            json!({ "email": format!("person{number}@example.com") }),
            None,
        )
        .await?;
    }

    app.get("/audit-events")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("events.data", 50)
        .equals("total", 60)
        .equals("events.data.0.subject", "person59@example.com");

    Ok(())
}

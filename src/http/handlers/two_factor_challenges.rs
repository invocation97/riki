use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::{audit, two_factor};
use crate::http::handlers::{dashboard, sessions};
use crate::models::{AuditEventAction, User};

const PENDING_LOGIN_SECONDS: i64 = 5 * 60;

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    code: Option<String>,
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if pending_user(&session).await?.is_none() {
        return Ok(redirect!(sessions::create).into_response());
    }

    Ok(inertia::render("auth/TwoFactorChallenge", props! {}).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, input: ValidRequest<Challenge>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    let Some(mut user) = pending_user(&session).await? else {
        return Ok(redirect!(sessions::create));
    };

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{}", user.id);

    // Counted before checking, so a burst of parallel guesses can't all slip in under the limit.
    rate_limit::attempt(&key, limit).await??;

    let code = filled(form.code);
    let used_recovery_code = code.is_none();

    let passed = match (code, filled(form.recovery_code)) {
        (Some(code), _) => two_factor::verify(&mut user, &code).await?,
        (None, Some(code)) => two_factor::use_recovery_code(&mut user, &code).await?,
        (None, None) => false,
    };

    if !passed {
        invalid!(code => "That code is invalid.");
    }

    rate_limit::clear(&key).await?;
    session.forget("login");
    auth.login(&user).await?;

    audit::record(
        &user,
        AuditEventAction::Login,
        ("user", user.id.to_string()),
        serde_json::json!({ "with": if used_recovery_code { "recovery_code" } else { "authenticator" } }),
        Some(request.ip()),
    )
    .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Remembers who passed the password step, without logging them in.
pub fn begin(session: &Session, user: &User) -> laravel::Result<()> {
    session.regenerate()?;
    session.put("login.user_id", user.id);
    session.put("login.started_at", laravel::now().timestamp().as_second());

    Ok(())
}

/// Whoever passed the password step in the last few minutes, unless their access was removed since.
async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<u64>("login.user_id") else {
        return Ok(None);
    };

    let started_at: i64 = session.get("login.started_at").unwrap_or(0);

    if laravel::now().timestamp().as_second() - started_at > PENDING_LOGIN_SECONDS {
        session.forget("login");

        return Ok(None);
    }

    Ok(User::find(id).await?.filter(|user| !user.is_removed()))
}

fn filled(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

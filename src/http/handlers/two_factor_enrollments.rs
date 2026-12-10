use laravel::db::Json;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::actions::{audit, two_factor};
use crate::http::handlers::{dashboard, recovery_codes};
use crate::models::{AuditEventAction, User};

const PENDING_SECRET: &str = "two_factor.pending_secret";

#[laravel::input]
#[validate(authenticated)]
pub struct Confirmation {
    #[validate(required)]
    code: String,
}

pub async fn create(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    if user.two_factor_confirmed_at.is_some() {
        return Ok(redirect!(dashboard::show).into_response());
    }

    // Reuse the pending secret so refreshing the page doesn't invalidate a QR code already scanned...
    let secret = match session.get::<String>(PENDING_SECRET) {
        Some(secret) => secret,
        None => {
            let secret = two_factor::new_secret();
            session.put(PENDING_SECRET, &secret);
            secret
        }
    };

    let totp = two_factor::totp(&secret, &user.email)?;
    let qr_code = two_factor::qr_code(&totp)?;

    Ok(inertia::render("auth/TwoFactorEnrollment", props! { qr_code, secret }).into_response())
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    input: ValidRequest<Confirmation>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if user.two_factor_confirmed_at.is_some() {
        return Ok(redirect!(dashboard::show));
    }

    let Some(secret) = session.get::<String>(PENDING_SECRET) else {
        return Ok(redirect!(create));
    };

    let totp = two_factor::totp(&secret, &user.email)?;

    let Some(step) = two_factor::matching_step(&totp, &form.code) else {
        invalid!(code => "That code is invalid. Check the time on your phone and try again.");
    };

    let codes = two_factor::recovery_codes();
    let hashes: Vec<String> = codes.iter().map(|code| two_factor::hash_code(code)).collect();

    update!(user {
        two_factor_secret: &secret,
        two_factor_confirmed_at: laravel::now(),
        two_factor_last_step: step,
        two_factor_recovery_codes: Json(hashes),
    })
    .await?;

    session.forget(PENDING_SECRET);

    // Setting up the second factor finishes a new account's first sign-in, which no challenge sees.
    audit::record(
        &user,
        AuditEventAction::Login,
        ("user", user.id.to_string()),
        serde_json::json!({ "with": "authenticator" }),
        Some(request.ip()),
    )
    .await?;

    Ok(redirect!(recovery_codes::show).with("recovery_codes", codes))
}

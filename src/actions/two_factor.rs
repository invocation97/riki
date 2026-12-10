use laravel::db::{self, Json};
use laravel::model::update;
use laravel::str;
use sha2::{Digest, Sha256};
use totp_rs::{Builder, Secret, Totp};

use crate::models::User;

pub fn new_secret() -> String {
    Secret::generate().to_base32()
}

pub fn totp(secret: &str, account: &str) -> laravel::Result<Totp> {
    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(secret)?)
        .with_issuer(Some(laravel::config().app.name.as_str()))
        .with_account_name(account)
        .build()?;

    Ok(totp)
}

pub fn qr_code(totp: &Totp) -> laravel::Result<String> {
    Ok(format!("data:image/png;base64,{}", totp.to_qr_base64()?))
}

/// Reads the clock through `laravel::now()` rather than `check_current` so tests can travel in time.
pub fn matching_step(totp: &Totp, code: &str) -> Option<i64> {
    let now = laravel::now().timestamp().as_second() as u64;

    totp.check(code.trim(), now).map(|step| step as i64)
}

pub async fn verify(user: &mut User, code: &str) -> laravel::Result<bool> {
    db::transaction(async |_| {
        *user = locked(user.id).await?;

        let Some(secret) = user.two_factor_secret.clone() else {
            return Ok(false);
        };

        let Some(step) = matching_step(&totp(&secret, &user.email)?, code) else {
            return Ok(false);
        };

        // totp-rs leaves replay protection to the caller: each time step may only be accepted once...
        if user.two_factor_last_step.is_some_and(|last| step <= last) {
            return Ok(false);
        }

        update!(user {
            two_factor_last_step: step
        })
        .await?;

        Ok(true)
    })
    .await
}

pub fn recovery_codes() -> Vec<String> {
    (0..8).map(|_| str::random(20)).collect()
}

pub fn hash_code(code: &str) -> String {
    hex::encode(Sha256::digest(code.trim()))
}

pub async fn use_recovery_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let hash = hash_code(code);

    db::transaction(async |_| {
        *user = locked(user.id).await?;

        let Some(codes) = user.two_factor_recovery_codes.clone() else {
            return Ok(false);
        };

        if !codes.contains(&hash) {
            return Ok(false);
        }

        let remaining: Vec<String> = codes.iter().filter(|code| **code != hash).cloned().collect();

        update!(user {
            two_factor_recovery_codes: Json(remaining)
        })
        .await?;

        Ok(true)
    })
    .await
}

/// The user as stored now, locked until the transaction ends: two requests with the same code take
/// turns, and the second sees the code already used.
async fn locked(id: u64) -> laravel::Result<User> {
    User::query()
        .filter(User::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await
}

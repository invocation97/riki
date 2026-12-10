use laravel::cache;
use laravel::errors::Status;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan};
use laravel::{db, str};
use sha2::{Digest, Sha256};

use crate::models::{Invitation, Role, User};

pub const VALID_FOR_DAYS: i64 = 7;

#[derive(Debug, thiserror::Error, Status)]
pub enum InvitationError {
    #[error("{email} is already on the team")]
    #[status(422)]
    AlreadyMember { email: String },
    #[error("{email} had their access removed. Restore it from the Team page instead.")]
    #[status(422)]
    Removed { email: String },
    #[error("This invitation has expired. Ask an admin to send a new one.")]
    #[status(410)]
    Expired,
    #[error("This invitation has already been used. Log in instead.")]
    #[status(410)]
    AlreadyAccepted,
}

/// Only the hash is stored, so a leaked database doesn't hand out working invitation links.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.trim()))
}

/// Returns the invitation with its token, which is never readable again.
pub async fn invite(inviter: &User, email: &str, role: Role) -> laravel::Result<(Invitation, String)> {
    if let Some(existing) = User::query().filter(User::email.eq(email)).first().await? {
        let email = email.to_owned();

        let error = if existing.is_removed() {
            InvitationError::Removed { email }
        } else {
            InvitationError::AlreadyMember { email }
        };

        return Err(error.into());
    }

    let token = str::random(48);

    // Inviting someone again replaces the earlier invitation, so only the newest link works. Invitations
    // to one address take turns, so two admins inviting it at once both succeed, the later one winning.
    let invitation = cache::lock(&format!("invitation:{email}"), 30.seconds())?
        .block(10.seconds())
        .get(async || replace_pending(inviter, email, role, &token).await)
        .await?;

    Ok((invitation, token))
}

async fn replace_pending(inviter: &User, email: &str, role: Role, token: &str) -> laravel::Result<Invitation> {
    db::transaction(async |_| {
        Invitation::query()
            .filter(Invitation::email.eq(email))
            .filter(Invitation::accepted_at.is_null())
            .delete()
            .await?;

        create!(Invitation {
            email,
            role,
            token_hash: hash_token(token),
            invited_by_id: inviter.id,
            expires_at: laravel::now().plus(VALID_FOR_DAYS.days()).timestamp(),
        })
        .await
    })
    .await
}

pub async fn find_by_token(token: &str) -> laravel::Result<Option<Invitation>> {
    Invitation::first_where(Invitation::token_hash.eq(hash_token(token))).await
}

pub fn ensure_usable(invitation: &Invitation) -> Result<(), InvitationError> {
    if invitation.accepted_at.is_some() {
        return Err(InvitationError::AlreadyAccepted);
    }

    if invitation.is_expired() {
        return Err(InvitationError::Expired);
    }

    Ok(())
}

pub async fn accept(mut invitation: Invitation, name: &str, password: &Password) -> laravel::Result<User> {
    ensure_usable(&invitation)?;

    let accepted = db::transaction(async |_| {
        let user = create!(User {
            name,
            email: &invitation.email,
            // The link only ever went to this address, so opening it proves they own it.
            email_verified_at: laravel::now(),
            password,
            role: invitation.role,
        })
        .await?;

        update!(invitation {
            accepted_at: laravel::now()
        })
        .await?;

        Ok(user)
    })
    .await;

    // Two requests can use the same link at the same moment; the unique email index settles it.
    match accepted {
        Err(error) if db::is_unique_violation(&error) => Err(InvitationError::AlreadyAccepted.into()),
        accepted => accepted,
    }
}

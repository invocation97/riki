use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use laravel::{inertia, mail};

use crate::actions::audit;
use crate::actions::invitations::{self, InvitationError, VALID_FOR_DAYS};
use crate::http::handlers::{invitation_acceptances, users};
use crate::mail::TeamInvitation;
use crate::models::{AuditEventAction, Invitation, Role, TeamPolicy, User};

#[laravel::input]
#[validate(authorize(TeamPolicy::manage))]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    role: Role,
}

pub async fn store(user: Authenticated<User>, input: ValidRequest<NewInvitation>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    let (invitation, token) = match invitations::invite(&user, &form.email, form.role).await {
        Err(error) if error.is::<InvitationError>() => invalid!(email => error.to_string()),
        result => result?,
    };

    audit::record(
        &user,
        AuditEventAction::UserInvited,
        ("invitation", invitation.id.to_string()),
        serde_json::json!({ "email": invitation.email, "role": invitation.role }),
        Some(request.ip()),
    )
    .await?;

    let url = route!(invitation_acceptances::create, &token)?;

    mail::to(invitation.email.as_str())
        .queue(TeamInvitation {
            inviter: user.name.clone(),
            team: laravel::config().app.name.clone(),
            url: url.clone(),
            valid_for_days: VALID_FOR_DAYS,
        })
        .await?;

    // Shown once, so the admin can pass the link on when outgoing email isn't set up.
    inertia::flash(
        "invitation",
        serde_json::json!({ "email": invitation.email, "url": url }),
    )?;

    Ok(redirect!(users::index))
}

pub async fn destroy(user: Authenticated<User>, invitation: Invitation, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, ()).await?;

    laravel::abort_if(invitation.accepted_at.is_some(), 404)?;

    audit::record(
        &user,
        AuditEventAction::InvitationRevoked,
        ("invitation", invitation.id.to_string()),
        serde_json::json!({ "email": invitation.email, "role": invitation.role }),
        Some(request.ip()),
    )
    .await?;

    invitation.delete().await?;

    Ok(redirect!(users::index))
}

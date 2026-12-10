pub mod removal;

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::actions::audit;
use crate::models::{AuditEvent, AuditEventAction, FolderGrant, Invitation, Role, TeamPolicy, User};

#[laravel::input]
#[validate(authorize(TeamPolicy::manage))]
pub struct RoleChange {
    role: Role,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(TeamPolicy::manage, ()).await?;

    let users = User::query().order_by(User::name).get().await?;
    let grants = FolderGrant::query().get().await?;

    let invitations = Invitation::query()
        .filter(Invitation::accepted_at.is_null())
        .latest(Invitation::created_at)
        .get()
        .await?;

    let mut members = Vec::with_capacity(users.len());

    for member in &users {
        // The last thing someone did that the audit log saw: a login, a reveal, a change.
        let last = AuditEvent::query()
            .filter(AuditEvent::actor_id.eq(member.id))
            .latest(AuditEvent::created_at)
            .first()
            .await?;

        members.push(json!({
            "id": member.id,
            "name": member.name,
            "email": member.email,
            "role": member.role,
            "has_two_factor": member.two_factor_confirmed_at.is_some(),
            "folders": grants.iter().filter(|grant| grant.user_id == member.id).count(),
            "last_active_at": last.map(|event| event.created_at),
            "removed_at": member.removed_at,
        }));
    }

    head::merge(Head::new().title("Team"));

    Ok(inertia::render(
        "users/Index",
        props! {
            users => members,
            invitations => invitations
                .iter()
                .map(|invitation| json!({
                    "id": invitation.id,
                    "email": invitation.email,
                    "role": invitation.role,
                    "expires_at": invitation.expires_at,
                    "is_expired": invitation.is_expired(),
                    "invited_by": users.iter().find(|each| each.id == invitation.invited_by_id).map(|each| &each.name),
                }))
                .collect::<Vec<_>>(),
        },
    ))
}

/// Makes someone an admin, or a member again. Nobody changes their own role, so the team always keeps an admin.
pub async fn update(
    user: Authenticated<User>,
    mut member: User,
    input: ValidRequest<RoleChange>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();

    if member.id == user.id {
        invalid!(role => "You can't change your own role. Ask another admin.");
    }

    if member.role != form.role {
        update!(member { role: form.role }).await?;

        audit::record(
            &user,
            AuditEventAction::RoleChanged,
            ("user", member.id.to_string()),
            json!({ "name": member.name, "email": member.email, "role": form.role }),
            Some(request.ip()),
        )
        .await?;
    }

    inertia::flash(
        "toast",
        format!(
            "{} is now {}.",
            member.name,
            match form.role {
                Role::Admin => "an admin",
                Role::Member => "a member",
            }
        ),
    )?;

    Ok(redirect!(index))
}

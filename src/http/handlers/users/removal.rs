use laravel::model::update;
use laravel::prelude::*;
use laravel::{db, inertia};
use serde_json::json;

use crate::actions::audit;
use crate::models::{AuditEventAction, FolderGrant, TeamPolicy, User};

/// Takes away someone's access: they're signed out on their next request and can't sign in again. Their
/// folder grants go too, so restoring them later doesn't quietly reopen folders. They stay on record,
/// so their name still stands on what they wrote and did.
pub async fn store(user: Authenticated<User>, mut member: User, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, ()).await?;

    if member.id == user.id {
        laravel::abort!(422, "You can't remove your own access. Ask another admin.");
    }

    if member.removed_at.is_none() {
        db::transaction(async |_| {
            update!(member {
                removed_at: Some(laravel::now().timestamp())
            })
            .await?;
            FolderGrant::query()
                .filter(FolderGrant::user_id.eq(member.id))
                .delete()
                .await?;

            audit::record(
                &user,
                AuditEventAction::UserRemoved,
                ("user", member.id.to_string()),
                json!({ "name": member.name, "email": member.email }),
                Some(request.ip()),
            )
            .await
        })
        .await?;
    }

    inertia::flash("toast", format!("Removed {}'s access.", member.name))?;

    Ok(redirect!(super::index))
}

/// Lets someone sign in again, with their role as it was. Folders have to be shared with them anew.
pub async fn destroy(user: Authenticated<User>, mut member: User, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::manage, ()).await?;

    if member.removed_at.is_some() {
        db::transaction(async |_| {
            update!(member { removed_at: None }).await?;

            audit::record(
                &user,
                AuditEventAction::UserRestored,
                ("user", member.id.to_string()),
                json!({ "name": member.name, "email": member.email }),
                Some(request.ip()),
            )
            .await
        })
        .await?;
    }

    inertia::flash("toast", format!("Restored {}'s access.", member.name))?;

    Ok(redirect!(super::index))
}

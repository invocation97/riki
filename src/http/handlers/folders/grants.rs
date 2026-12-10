use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::audit;
use crate::models::{AccessLevel, AuditEventAction, Folder, FolderGrant, FolderPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewGrant {
    #[validate(required, exists(User::id))]
    user_id: u64,
    level: AccessLevel,
}

/// Granting access to someone who already has a grant here changes their level.
pub async fn store(
    user: Authenticated<User>,
    folder: Folder,
    input: ValidRequest<NewGrant>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    user.authorize(FolderPolicy::manage_access, &folder).await?;

    FolderGrant::update_or_create(
        FolderGrant::folder_id.eq(folder.id) & FolderGrant::user_id.eq(form.user_id),
        create!(FolderGrant { level: form.level, .. }),
    )
    .await?;

    audit::record(
        &user,
        AuditEventAction::GrantChanged,
        ("folder", folder.id.to_string()),
        json!({ "folder": folder.name, "user_id": form.user_id, "level": form.level }),
        Some(request.ip()),
    )
    .await?;

    Ok(redirect!(super::show, &folder))
}

pub async fn destroy(user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    // The route names its parameter after the resource (`grant`), not the model (`folder_grant`).
    let grant: FolderGrant = request.model("grant").await?;
    let folder = Folder::find_or_fail(grant.folder_id).await?;

    user.authorize(FolderPolicy::manage_access, &folder).await?;

    audit::record(
        &user,
        AuditEventAction::GrantChanged,
        ("folder", folder.id.to_string()),
        json!({ "folder": folder.name, "user_id": grant.user_id, "level": null }),
        Some(request.ip()),
    )
    .await?;

    grant.delete().await?;

    Ok(redirect!(super::show, &folder))
}

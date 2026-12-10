use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::actions::{audit, pages};
use crate::models::{AuditEventAction, Folder, Page, PagePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Destination {
    #[validate(required, exists(Folder::id))]
    folder_id: Uuid,
}

/// Moves the page into another folder. Whoever can open that folder can then open the page.
pub async fn store(
    user: Authenticated<User>,
    mut page: Page,
    input: ValidRequest<Destination>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    user.authorize(PagePolicy::update, &page).await?;

    let folder = Folder::find_or_fail(form.folder_id).await?;
    user.authorize(PagePolicy::create, &folder).await?;

    let from = Folder::find_or_fail(page.folder_id).await?;
    pages::move_to(&mut page, &folder).await?;

    audit::record(
        &user,
        AuditEventAction::PageMoved,
        ("page", page.id.to_string()),
        json!({ "title": page.title, "from": from.name, "to": folder.name }),
        Some(request.ip()),
    )
    .await?;

    inertia::flash("toast", format!("Moved to {}.", folder.name))?;

    Ok(Redirect::back())
}

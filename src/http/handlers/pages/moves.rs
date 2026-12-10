use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::pages;
use crate::models::{Folder, Page, PagePolicy, User};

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
    Valid(form): Valid<Destination>,
) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::update, &page).await?;

    let folder = Folder::find_or_fail(form.folder_id).await?;
    user.authorize(PagePolicy::create, &folder).await?;

    pages::move_to(&mut page, &folder).await?;

    inertia::flash("toast", format!("Moved to {}.", folder.name))?;

    Ok(Redirect::back())
}

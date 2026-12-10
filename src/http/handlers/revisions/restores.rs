use laravel::inertia;
use laravel::prelude::*;

use crate::actions::pages;
use crate::http::handlers::folders;
use crate::models::{Page, PagePolicy, PageRevision, User};

/// Saves an earlier version as the page's newest one, then opens the page.
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Redirect> {
    let revision: PageRevision = request.model("revision").await?;
    let mut page = Page::find_or_fail(revision.page_id).await?;
    user.authorize(PagePolicy::update, &page).await?;

    pages::restore_revision(&mut page, &revision, &user, Some(request.ip())).await?;

    inertia::flash(
        "toast",
        "Restored an earlier version. The version it replaced is still in the history.",
    )?;

    Ok(redirect!(folders::pages::show, &page))
}

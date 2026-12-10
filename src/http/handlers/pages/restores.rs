use laravel::inertia;
use laravel::prelude::*;

use crate::actions::pages;
use crate::http::handlers::folders;
use crate::models::{Page, PagePolicy, User};

/// Brings a page back from the trash, with its history and secrets.
pub async fn store(user: Authenticated<User>, mut page: Page, request: Request) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::restore, &page).await?;

    pages::restore(&mut page, &user, Some(request.ip())).await?;

    inertia::flash("toast", format!("Restored \u{201c}{}\u{201d}.", page.title))?;

    Ok(redirect!(folders::pages::show, &page))
}

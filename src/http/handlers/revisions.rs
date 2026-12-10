use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::pages::revisions::{self, Comparison};
use crate::models::{Page, PagePolicy, PageRevision, User};

pub mod restores;

pub async fn show(
    user: Authenticated<User>,
    Query(comparison): Query<Comparison>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    let revision: PageRevision = request.model("revision").await?;
    let page = Page::find_or_fail(revision.page_id).await?;
    user.authorize(PagePolicy::view, &page).await?;

    revisions::render(&user, &page, &revision, &comparison).await
}

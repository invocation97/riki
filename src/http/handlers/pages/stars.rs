use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Page, PagePolicy, Star, User};

/// Keeps the page at hand on Home. Starring it twice changes nothing.
pub async fn store(user: Authenticated<User>, page: Page) -> laravel::Result<Json<Value>> {
    user.authorize(PagePolicy::view, &page).await?;

    let star = Star::update_or_create(
        Star::user_id.eq(user.id) & Star::page_id.eq(page.id),
        create!(Star { .. }),
    )
    .await?;

    Ok(Json(json!({ "id": star.id })))
}

pub async fn destroy(user: Authenticated<User>, star: Star) -> laravel::Result<NoContent> {
    laravel::abort_if(star.user_id != user.id, 404)?;

    star.delete().await?;

    Ok(NoContent)
}

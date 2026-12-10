use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::secrets;
use crate::http::handlers::pages::secrets::page_of;
use crate::models::{PagePolicy, Secret, User};

/// Revealing is its own resource: every reveal is a record in the audit log.
pub async fn store(user: Authenticated<User>, secret: Secret, request: Request) -> laravel::Result<Json<Value>> {
    if secret.deleted_at.is_some() {
        laravel::abort!(404);
    }

    user.authorize(PagePolicy::view, &page_of(&secret).await?).await?;

    let value = secrets::reveal(&secret, &user, Some(request.ip())).await?;

    Ok(Json(json!({ "value": value })))
}

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::secrets;
use crate::http::handlers::pages::secrets::page_of;
use crate::models::{PagePolicy, Secret, SecretVersion, User};

/// An earlier value is revealed like the current one, and the reveal is audited the same way.
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let version: SecretVersion = request.model("secret_version").await?;
    let secret = Secret::find_or_fail(version.secret_id).await?;
    user.authorize(PagePolicy::view, &page_of(&secret).await?).await?;

    let value = secrets::reveal_version(&secret, &version, &user, Some(request.ip())).await?;

    Ok(Json(json!({ "value": value })))
}

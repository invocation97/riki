use laravel::prelude::*;
use serde_json::Value;

use crate::actions::secrets;
use crate::http::handlers::pages::secrets::{page_of, shown};
use crate::models::{PagePolicy, Secret, SecretVersion, User};

/// Puts an earlier value back as the secret's newest one.
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let version: SecretVersion = request.model("secret_version").await?;
    let mut secret = Secret::find_or_fail(version.secret_id).await?;

    if secret.deleted_at.is_some() {
        laravel::abort!(404);
    }

    user.authorize(PagePolicy::update, &page_of(&secret).await?).await?;

    if secret.is_variable() && !version.is_shown_on(&secret) {
        laravel::abort!(
            409,
            "This value was set while it was a secret. Reveal it and enter it as the variable's value instead."
        );
    }

    secrets::restore_version(&mut secret, &version, &user, Some(request.ip())).await?;

    Ok(Json(shown(&secret)))
}

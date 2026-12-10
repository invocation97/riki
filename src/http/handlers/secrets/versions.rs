use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::pages::secrets::page_of;
use crate::models::{PagePolicy, PageRevision, Secret, SecretVersion, User};

/// Every value the secret has held, newest first, with the page versions that used each one.
/// A variable's values come along; a secret's wait to be revealed.
pub async fn index(user: Authenticated<User>, secret: Secret) -> laravel::Result<Json<Value>> {
    let page = page_of(&secret).await?;
    user.authorize(PagePolicy::view, &page).await?;

    let versions = SecretVersion::query()
        .filter(SecretVersion::secret_id.eq(secret.id))
        .order_by(SecretVersion::created_at.desc())
        .order_by(SecretVersion::id.desc())
        .get()
        .await?;
    let revisions = PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .order_by(PageRevision::number)
        .get()
        .await?;
    let authors = User::query()
        .filter(
            User::id.is_in(
                versions
                    .iter()
                    .filter_map(|version| version.created_by_id)
                    .collect::<Vec<_>>(),
            ),
        )
        .get()
        .await?;

    Ok(Json(json!({
        "page": { "id": page.id, "title": page.title, "revision": page.revision },
        "versions": versions.iter().enumerate().map(|(index, version)| json!({
            "id": version.id,
            "created_at": version.created_at,
            "created_by": authors.iter().find(|author| Some(author.id) == version.created_by_id).map(|author| &author.name),
            "is_current": index == 0,
            "value": version.is_shown_on(&secret).then(|| String::clone(&version.value)),
            "revisions": revisions
                .iter()
                .filter(|revision| revision.secret_versions.get(&secret.id) == Some(&version.id))
                .map(|revision| json!({ "id": revision.id, "number": revision.number }))
                .collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })))
}

use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::secrets;
use crate::models::{Page, PagePolicy, Secret, SecretKind, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewSecret {
    kind: Option<SecretKind>,
    #[validate(required, max_length(200))]
    label: String,
    #[validate(required, max_length(20000))]
    value: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SecretChanges {
    /// Left out, the kind stays as it is.
    kind: Option<SecretKind>,
    #[validate(required, max_length(200))]
    label: String,
    /// Left out, the value stays as it is.
    #[validate(max_length(20000))]
    value: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    page: Page,
    input: ValidRequest<NewSecret>,
) -> laravel::Result<Created<Value>> {
    let (form, request) = input.into_parts();
    user.authorize(PagePolicy::update, &page).await?;

    let kind = form.kind.unwrap_or_default();
    let secret = secrets::create(&page, kind, &form.label, &form.value, &user, Some(request.ip())).await?;

    Ok(Created(shown(&secret)))
}

pub async fn update(user: Authenticated<User>, input: ValidRequest<SecretChanges>) -> laravel::Result<Json<Value>> {
    let (form, request) = input.into_parts();
    let mut secret = find(&request).await?;
    user.authorize(PagePolicy::update, &page_of(&secret).await?).await?;

    let kind = form.kind.unwrap_or(secret.kind);

    // Every reader sees a variable's value, so a secret's hidden value doesn't carry over unrevealed.
    if secret.kind == SecretKind::Secret && kind == SecretKind::Variable && form.value.is_none() {
        invalid!(value => "Enter the variable's value. The secret's value stays hidden, so it isn't carried over.");
    }

    secrets::update(
        &mut secret,
        kind,
        &form.label,
        form.value.as_deref(),
        &user,
        Some(request.ip()),
    )
    .await?;

    Ok(Json(shown(&secret)))
}

pub async fn destroy(user: Authenticated<User>, request: Request) -> laravel::Result<NoContent> {
    let mut secret = find(&request).await?;
    user.authorize(PagePolicy::update, &page_of(&secret).await?).await?;

    secrets::delete(&mut secret, &user, Some(request.ip())).await?;

    Ok(NoContent)
}

/// How a page shows a secret. A variable's value comes along; a secret's waits to be revealed.
pub(crate) fn shown(secret: &Secret) -> Value {
    json!({
        "id": secret.id,
        "kind": secret.kind,
        "label": secret.label,
        "value": secret.is_variable().then(|| String::clone(&secret.value)),
    })
}

/// A secret taken off its page lives on only in the page's history.
async fn find(request: &Request) -> laravel::Result<Secret> {
    let secret: Secret = request.model("secret").await?;

    if secret.deleted_at.is_some() {
        laravel::abort!(404);
    }

    Ok(secret)
}

pub(crate) async fn page_of(secret: &Secret) -> laravel::Result<Page> {
    Page::find_or_fail(secret.page_id).await
}

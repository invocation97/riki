use std::collections::HashMap;

use laravel::db;
use laravel::head::{self, Head};
use laravel::http::StatusCode;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::actions::pages::{self, PageError, UNTITLED};
use crate::http::handlers::folders;
use crate::http::handlers::pages::secrets::shown;
use crate::models::{Folder, Page, PagePolicy, PageRevision, Secret, Star, Template, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewPage {
    #[validate(max_length(255))]
    title: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PageChanges {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(500000))]
    body: Option<String>,
    revision: i32,
}

/// Adds an empty page and opens it, so writing starts right away.
pub async fn store(
    user: Authenticated<User>,
    folder: Folder,
    input: ValidRequest<NewPage>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    user.authorize(PagePolicy::create, &folder).await?;

    let title = form.title.as_deref().unwrap_or(UNTITLED);
    let page = pages::create(&folder, title, "", &user, Some(request.ip())).await?;

    Ok(redirect!(show, &page))
}

pub async fn show(user: Authenticated<User>, page: Page) -> laravel::Result<inertia::Page> {
    user.authorize(PagePolicy::view, &page).await?;

    let folder = Folder::find_or_fail(page.folder_id).await?;
    let secrets = Secret::query()
        .filter(Secret::page_id.eq(page.id))
        .filter(Secret::deleted_at.is_null())
        .order_by(Secret::created_at)
        .get()
        .await?;
    let editor = match page.updated_by_id {
        Some(id) => User::find(id).await?,
        None => None,
    };
    let can_update = user.can(PagePolicy::update, &page).await?;
    let versions = PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .count()
        .await?;
    let page_id = page.id;
    // Counted in SQL: loading the versions would decrypt every value the secrets ever held.
    let value_counts: HashMap<Uuid, i64> = db::query!(
        "SELECT secret_id, count(*) AS total FROM secret_versions \
         WHERE secret_id IN (SELECT id FROM secrets WHERE page_id = {page_id} AND deleted_at IS NULL) \
         GROUP BY secret_id"
    )
    .select_as::<ValueCount>()
    .await?
    .into_iter()
    .map(|count| (count.secret_id, count.total))
    .collect();

    let star = Star::query()
        .filter(Star::user_id.eq(user.id))
        .filter(Star::page_id.eq(page.id))
        .first()
        .await?;

    pages::visit(&page, &user).await?;

    head::merge(Head::new().title(&page.title));

    Ok(inertia::render(
        "pages/Show",
        props! {
            page => json!({
                "id": page.id,
                "title": page.title,
                "body": page.body,
                "revision": page.revision,
                "updated_at": page.updated_at,
                "updated_by": editor.map(|editor| editor.name),
            }),
            folder => json!({ "id": folder.id, "name": folder.name }),
            ancestors => folders::trail(&folder, &user).await?,
            secrets => secrets.iter().map(shown).collect::<Vec<_>>(),
            value_counts,
            versions,
            star_id => star.map(|star| star.id),
            can => json!({ "update": can_update, "delete": user.can(PagePolicy::delete, &page).await? }),
            templates => if can_update { templates().await? } else { Vec::new() },
        },
    ))
}

#[derive(db::FromRow)]
struct ValueCount {
    secret_id: Uuid,
    total: i64,
}

/// The editor saves here. It answers in JSON so the page never reloads under the cursor.
pub async fn update(
    user: Authenticated<User>,
    mut page: Page,
    input: ValidRequest<PageChanges>,
) -> laravel::Result<Response> {
    let (form, request) = input.into_parts();
    user.authorize(PagePolicy::update, &page).await?;

    let body = form.body.as_deref().unwrap_or_default();

    match pages::edit(&mut page, form.revision, &form.title, body, &user, Some(request.ip())).await {
        Err(error) if error.is::<PageError>() => {
            let current = Page::find_or_fail(page.id).await?;
            let editor = match current.updated_by_id {
                Some(id) => User::find(id).await?,
                None => None,
            };

            Ok((
                StatusCode::CONFLICT,
                Json(json!({ "message": error.to_string(), "updated_by": editor.map(|editor| editor.name) })),
            )
                .into_response())
        }
        Err(error) => Err(error),
        Ok(()) => Ok(Json(json!({ "revision": page.revision, "updated_at": page.updated_at })).into_response()),
    }
}

/// Deleting moves the page to the trash, from where it can be restored for a while.
pub async fn destroy(user: Authenticated<User>, mut page: Page, request: Request) -> laravel::Result<Redirect> {
    user.authorize(PagePolicy::delete, &page).await?;

    pages::trash(&mut page, &user, Some(request.ip())).await?;

    inertia::flash("toast", format!("Moved \u{201c}{}\u{201d} to the trash.", page.title))?;
    inertia::flash(
        "toast_action",
        json!({ "label": "Undo", "href": format!("/pages/{}/restores", page.id) }),
    )?;

    Ok(redirect!(folders::show, page.folder_id))
}

async fn templates() -> laravel::Result<Vec<Value>> {
    let templates = Template::query().order_by(Template::name).get().await?;

    Ok(templates
        .iter()
        .map(|template| {
            json!({ "key": template.id, "name": template.name, "description": template.description, "body": template.body })
        })
        .collect())
}

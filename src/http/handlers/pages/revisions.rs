use std::collections::HashMap;

use laravel::db::{self, Json};
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::http::handlers::folders;
use crate::models::{Folder, Page, PagePolicy, PageRevision, Secret, SecretVersion, User};

#[laravel::query]
pub struct Comparison {
    /// The revision number to compare against. Left out, the comparison runs to the current version.
    to: Option<i32>,
    /// Narrows the list to the saves that changed this secret.
    secret: Option<Uuid>,
}

/// The page's history, opened on its latest save.
pub async fn index(
    user: Authenticated<User>,
    page: Page,
    Query(comparison): Query<Comparison>,
) -> laravel::Result<inertia::Page> {
    user.authorize(PagePolicy::view, &page).await?;

    let latest = PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .order_by(PageRevision::number.desc())
        .first_or_fail()
        .await?;

    render(&user, &page, &latest, &comparison).await
}

/// Shows one save of the page beside the list of all of them, compared with another save.
/// Secrets show the value they held at each end of the comparison.
pub(crate) async fn render(
    user: &User,
    page: &Page,
    selected: &PageRevision,
    comparison: &Comparison,
) -> laravel::Result<inertia::Page> {
    let folder = Folder::find_or_fail(page.folder_id).await?;
    let revisions = listed(page.id).await?;
    let current = revisions.first().map_or(selected.number, |each| each.number);

    // With no other end named, an older save is compared with the current one, and the current
    // one with the save before it.
    let (from, to) = match comparison
        .to
        .filter(|to| revisions.iter().any(|each| each.number == *to))
    {
        Some(other) => (selected.number, other),
        None if selected.number == current => {
            let previous = revisions.iter().find(|each| each.number < selected.number);

            (previous.map_or(selected.number, |each| each.number), selected.number)
        }
        None => (selected.number, current),
    };

    // Only the two ends of the comparison need their text.
    let ends = PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .filter(PageRevision::number.is_in([from, to]))
        .get()
        .await?;
    let end = |number: i32| ends.iter().find(|each| each.number == number).unwrap_or(selected);
    let (from, to) = (end(from), end(to));

    let authors = User::query()
        .filter(
            User::id.is_in(
                revisions
                    .iter()
                    .filter_map(|each| each.created_by_id)
                    .collect::<Vec<_>>(),
            ),
        )
        .get()
        .await?;
    let author = |id: Option<u64>| {
        authors
            .iter()
            .find(|author| Some(author.id) == id)
            .map(|author| author.name.clone())
    };

    let secrets = Secret::query()
        .filter(Secret::page_id.eq(page.id))
        .order_by(Secret::created_at)
        .get()
        .await?;
    let version_ids: Vec<Uuid> = [from, to, selected]
        .iter()
        .flat_map(|revision| revision.secret_versions.values().copied())
        .collect();
    let versions = SecretVersion::query()
        .filter(SecretVersion::id.is_in(&version_ids))
        .get()
        .await?;

    let held = |secret: &Secret, revision: &PageRevision| {
        let version = revision
            .secret_versions
            .get(&secret.id)
            .and_then(|id| versions.iter().find(|version| version.id == *id))?;

        Some(json!({
            "version_id": version.id,
            "set_at": version.created_at,
            "value": version.is_shown_on(secret).then(|| String::clone(&version.value)),
        }))
    };

    // The first save after the compared-from one where the secret held another value.
    let replaced_in = |secret: &Secret| {
        let held_then = from.secret_versions.get(&secret.id)?;

        revisions
            .iter()
            .rev()
            .filter(|each| each.number > from.number)
            .find(|each| each.secret_versions.get(&secret.id) != Some(held_then))
            .map(|each| each.number)
    };

    let list: Vec<Value> = revisions
        .iter()
        .enumerate()
        .map(|(index, each)| {
            let before = revisions.get(index + 1);

            json!({
                "id": each.id,
                "number": each.number,
                "title": each.title,
                "created_at": each.created_at,
                "created_by": author(each.created_by_id),
                "summary": each.restored_from.map_or_else(|| each.summary.clone(), |number| format!("Restored version {number}")),
                "changed_secrets": changed_secrets(each, before),
            })
        })
        .collect();

    let shown = |revision: &PageRevision| {
        json!({
            "id": revision.id,
            "number": revision.number,
            "title": revision.title,
            "body": revision.body,
            "created_at": revision.created_at,
            "created_by": author(revision.created_by_id),
            "is_current": revision.number == current,
        })
    };

    head::merge(Head::new().title(format!("History of {}", page.title)));

    Ok(inertia::render(
        "pages/History",
        props! {
            page => json!({ "id": page.id, "title": page.title, "revision": page.revision }),
            folder => json!({ "id": folder.id, "name": folder.name }),
            ancestors => folders::trail(&folder, user).await?,
            revisions => list,
            selected => shown(selected),
            from => shown(from),
            to => shown(to),
            secrets => secrets.iter().map(|secret| json!({
                "id": secret.id,
                "kind": secret.kind,
                "label": secret.label,
                "is_deleted": secret.deleted_at.is_some(),
                "from": held(secret, from),
                "to": held(secret, to),
                "replaced_in": replaced_in(secret),
            })).collect::<Vec<Value>>(),
            focus_secret => comparison.secret,
            can => json!({ "restore": user.can(PagePolicy::update, page).await? }),
        },
    ))
}

/// A save as the history list shows it: everything but its text.
#[derive(db::FromRow)]
pub(crate) struct Listed {
    pub id: Uuid,
    pub number: i32,
    title: String,
    created_at: Timestamp,
    created_by_id: Option<u64>,
    restored_from: Option<i32>,
    summary: String,
    pub secret_versions: Json<HashMap<Uuid, Uuid>>,
}

/// Every save of the page, newest first.
pub(crate) async fn listed(page_id: Uuid) -> laravel::Result<Vec<Listed>> {
    db::query!(
        "SELECT id, number, title, created_at, created_by_id, restored_from, summary, secret_versions \
         FROM page_revisions WHERE page_id = {page_id} ORDER BY number DESC"
    )
    .select_as::<Listed>()
    .await
}

/// The secrets whose value this save recorded for the first time, or differently from the save before.
fn changed_secrets(revision: &Listed, before: Option<&Listed>) -> Vec<Uuid> {
    let Some(before) = before else {
        return Vec::new();
    };

    revision
        .secret_versions
        .iter()
        .filter(|(secret, version)| before.secret_versions.get(secret) != Some(version))
        .map(|(secret, _)| *secret)
        .collect()
}

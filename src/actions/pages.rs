use std::collections::HashMap;
use std::net::IpAddr;

use laravel::db::{self, Json};
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::actions::{audit, secrets};
use crate::models::{AuditEventAction, Folder, Page, PageRevision, PageVisit, Secret, User};

pub const UNTITLED: &str = "Untitled";

/// How long a deleted page waits in the trash before it, its history and its secrets are erased.
pub const TRASH_DAYS: i64 = 30;

#[derive(Debug, thiserror::Error, Status)]
pub enum PageError {
    #[error("Someone else saved this while you were editing it.")]
    #[status(409)]
    Conflict,
}

fn subject(page: &Page) -> (&'static str, String) {
    ("page", page.id.to_string())
}

pub async fn create(
    folder: &Folder,
    title: &str,
    body: &str,
    author: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<Page> {
    db::transaction(async |_| {
        let page = create!(Page {
            folder,
            title,
            body,
            created_by_id: author.id,
            updated_by_id: author.id,
        })
        .await?;

        record_revision(&page).await?;

        audit::record(
            author,
            AuditEventAction::PageCreated,
            subject(&page),
            json!({ "title": page.title, "folder_id": page.folder_id }),
            ip,
        )
        .await?;

        Ok(page)
    })
    .await
}

/// An editor's save: the page changes and the save goes in the audit log, naming the old title on a rename.
pub async fn edit(
    page: &mut Page,
    revision: i32,
    title: &str,
    body: &str,
    editor: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<()> {
    let old_title = page.title.clone();

    db::transaction(async |_| {
        save(page, revision, title, body, editor).await?;

        audit::record(
            editor,
            AuditEventAction::PageUpdated,
            subject(page),
            json!({
                "title": page.title,
                "revision": page.revision,
                "renamed_from": (old_title != page.title).then_some(&old_title),
            }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn move_to(page: &mut Page, folder: &Folder) -> laravel::Result<()> {
    update!(page { folder_id: folder.id }).await?;

    Ok(())
}

/// Saves the editor's copy, unless the page changed since that copy was loaded at `revision`.
/// Every save is kept in the page's history.
pub async fn save(page: &mut Page, revision: i32, title: &str, body: &str, editor: &User) -> laravel::Result<()> {
    db::transaction(async |_| {
        let unchanged_since_loaded = Page::query()
            .filter(Page::id.eq(page.id))
            .filter(Page::revision.eq(revision));

        // One conditional UPDATE, so two editors saving at the same moment can't both win.
        let saved = update!(unchanged_since_loaded {
            title,
            body,
            revision: revision + 1,
            updated_by_id: editor.id,
        })
        .await?;

        if saved == 0 {
            return Err(PageError::Conflict.into());
        }

        *page = Page::find_or_fail(page.id).await?;

        record_revision(page).await?;

        Ok(())
    })
    .await
}

/// Writes the page as it stands into its history, along with the value each of its secrets holds.
pub async fn record_revision(page: &Page) -> laravel::Result<PageRevision> {
    let secret_versions = secrets::current_versions(page).await?;
    let before = PageRevision::query()
        .filter(PageRevision::page_id.eq(page.id))
        .filter(PageRevision::number.lt(page.revision))
        .order_by(PageRevision::number.desc())
        .first()
        .await?;
    let labels = secrets::labels(page.id).await?;
    let summary = summarize(&page.title, &page.body, &secret_versions, before.as_ref(), &labels);

    create!(PageRevision {
        page_id: page.id,
        number: page.revision,
        title: page.title.clone(),
        body: page.body.clone(),
        secret_versions: Json(secret_versions),
        created_by_id: page.updated_by_id,
        summary,
    })
    .await
}

/// What a save did, in a few words: "Renamed from “Prod DB”, changed Superuser password". Worked out
/// when the save is written, so the history list never needs every version's text.
pub fn summarize(
    title: &str,
    body: &str,
    secret_versions: &HashMap<Uuid, Uuid>,
    before: Option<&PageRevision>,
    labels: &HashMap<Uuid, String>,
) -> String {
    let Some(before) = before else {
        return "Created the page".to_owned();
    };

    let label = |secret: &Uuid| labels.get(secret).map_or("a secret", String::as_str);
    let mut parts = Vec::new();

    if title != before.title {
        parts.push(format!("renamed from \u{201c}{}\u{201d}", before.title));
    }

    let referenced_before = secrets::references(&before.body);

    for secret in secrets::references(body) {
        if !referenced_before.contains(&secret) {
            parts.push(format!("added {}", label(&secret)));
        } else if secret_versions.get(&secret) != before.secret_versions.get(&secret) {
            parts.push(format!("changed {}", label(&secret)));
        }
    }

    for secret in &referenced_before {
        if !body.contains(&secret.to_string()) {
            parts.push(format!("removed {}", label(secret)));
        }
    }

    if strip_secrets(body) != strip_secrets(&before.body) {
        parts.push("edited text".to_owned());
    }

    if parts.is_empty() {
        return "Saved without changes".to_owned();
    }

    let joined = parts.join(", ");
    let mut letters = joined.chars();

    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// The text without its secret lines, so adding a secret alone doesn't count as editing the text.
fn strip_secrets(body: &str) -> String {
    body.lines()
        .filter(|line| !line.trim().starts_with("{{secret "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Saves an earlier revision's text as the newest one, so the text it replaces stays in the history too.
/// Secrets the old text shows come back to the page with their current values.
pub async fn restore_revision(
    page: &mut Page,
    revision: &PageRevision,
    editor: &User,
    ip: Option<IpAddr>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let referenced = secrets::references(&revision.body);
        let removed = Secret::query()
            .filter(Secret::page_id.eq(page.id))
            .filter(Secret::id.is_in(&referenced))
            .filter(Secret::deleted_at.is_not_null());

        update!(removed {
            deleted_at: None::<laravel::time::Timestamp>
        })
        .await?;

        save(page, page.revision, &revision.title, &revision.body, editor).await?;

        let newest = PageRevision::query()
            .filter(PageRevision::page_id.eq(page.id))
            .filter(PageRevision::number.eq(page.revision));

        update!(newest {
            restored_from: Some(revision.number)
        })
        .await?;

        audit::record(
            editor,
            AuditEventAction::PageRevisionRestored,
            subject(page),
            json!({ "title": page.title, "restored_revision": revision.number }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

/// Notes that the user opened the page, for the recent pages on Home.
pub async fn visit(page: &Page, user: &User) -> laravel::Result<()> {
    PageVisit::update_or_create(
        PageVisit::user_id.eq(user.id) & PageVisit::page_id.eq(page.id),
        create!(PageVisit {
            visited_at: laravel::now().timestamp(),
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Moves the page to the trash, where it can be restored until it's deleted for good.
pub async fn trash(page: &mut Page, actor: &User, ip: Option<IpAddr>) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(page {
            deleted_at: Some(laravel::now().timestamp()),
            deleted_by_id: actor.id,
        })
        .await?;

        audit::record(
            actor,
            AuditEventAction::PageDeleted,
            subject(page),
            json!({ "title": page.title, "folder_id": page.folder_id }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn restore(page: &mut Page, actor: &User, ip: Option<IpAddr>) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(page {
            deleted_at: None::<laravel::time::Timestamp>,
            deleted_by_id: None::<u64>,
        })
        .await?;

        audit::record(
            actor,
            AuditEventAction::PageRestored,
            subject(page),
            json!({ "title": page.title, "folder_id": page.folder_id }),
            ip,
        )
        .await?;

        Ok(())
    })
    .await
}

/// Erases pages that have been in the trash too long. Their history and secrets go with them.
pub async fn empty_trash() -> laravel::Result<u64> {
    let cutoff = laravel::now().minus(TRASH_DAYS.days()).timestamp();

    Page::query().filter(Page::deleted_at.lt(cutoff)).delete().await
}

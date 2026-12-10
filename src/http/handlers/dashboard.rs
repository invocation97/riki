use std::collections::HashMap;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::http::handlers::search::path_of;
use crate::models::{AuditEvent, AuditEventAction, Folder, FolderGrant, Page, PageVisit, Star, User};

/// How many recent pages and reveals Home lists.
const RECENT: u64 = 6;

/// Home: what the user opened, revealed and starred lately, and the folders shared with them.
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<inertia::Page> {
    let folders = Folder::visible_to(&user).await?;
    let by_id: HashMap<Uuid, &Folder> = folders.iter().map(|folder| (folder.id, folder)).collect();
    let place = |page: &Page| {
        by_id.get(&page.folder_id).map(|folder| {
            let above = path_of(folder, &by_id);

            if above.is_empty() {
                folder.name.clone()
            } else {
                format!("{above} / {}", folder.name)
            }
        })
    };

    let visits = PageVisit::query()
        .filter(PageVisit::user_id.eq(user.id))
        .order_by(PageVisit::visited_at.desc())
        .limit(RECENT * 2)
        .get()
        .await?;
    let reveals = AuditEvent::query()
        .filter(AuditEvent::actor_id.eq(user.id))
        .filter(AuditEvent::action.eq(AuditEventAction::SecretRevealed))
        .latest(AuditEvent::created_at)
        .limit(50)
        .get()
        .await?;
    let stars = Star::query()
        .filter(Star::user_id.eq(user.id))
        .order_by(Star::created_at)
        .get()
        .await?;

    // Only the pages those mention, and only where the user can still open them.
    let revealed_on = |event: &AuditEvent| -> Option<Uuid> { event.metadata.get("page_id")?.as_str()?.parse().ok() };
    let wanted: Vec<Uuid> = visits
        .iter()
        .map(|visit| visit.page_id)
        .chain(reveals.iter().filter_map(revealed_on))
        .chain(stars.iter().map(|star| star.page_id))
        .collect();
    let pages = if wanted.is_empty() {
        Vec::new()
    } else {
        Page::query()
            .filter(Page::id.is_in(&wanted))
            .filter(Page::deleted_at.is_null())
            .get()
            .await?
    };
    let page = |id: Uuid| {
        pages
            .iter()
            .find(|page| page.id == id && by_id.contains_key(&page.folder_id))
    };

    let recent: Vec<Value> = visits
        .iter()
        .filter_map(|visit| {
            let page = page(visit.page_id)?;
            let edited = page.updated_by_id == Some(user.id) && page.updated_at >= visit.visited_at;

            Some(json!({
                "id": page.id,
                "title": page.title,
                "path": place(page),
                "at": if edited { page.updated_at } else { visit.visited_at },
                "is_edit": edited,
            }))
        })
        .take(RECENT as usize)
        .collect();

    let mut seen = Vec::new();
    let revealed: Vec<Value> = reveals
        .iter()
        .filter(|event| {
            let first = !seen.contains(&event.subject_id);
            seen.push(event.subject_id.clone());
            first
        })
        .filter_map(|event| {
            let page = page(revealed_on(event)?)?;

            Some(json!({
                "secret": event.metadata.get("label"),
                "page": { "id": page.id, "title": page.title },
                "at": event.created_at,
            }))
        })
        .take(RECENT as usize)
        .collect();

    let starred: Vec<Value> = stars
        .iter()
        .filter_map(|star| {
            let page = page(star.page_id)?;

            Some(json!({ "star_id": star.id, "id": page.id, "title": page.title, "path": place(page) }))
        })
        .collect();

    let grants = FolderGrant::query()
        .filter(FolderGrant::user_id.eq(user.id))
        .get()
        .await?;
    let counts =
        db::query!("SELECT folder_id, count(*) AS total FROM pages WHERE deleted_at IS NULL GROUP BY folder_id")
            .select_as::<FolderCount>()
            .await?;
    let shared: Vec<Value> = folders
        .iter()
        .filter(|folder| folder.parent_id.is_none_or(|parent| !by_id.contains_key(&parent)))
        .map(|folder| {
            let inside = |count: &&FolderCount| {
                count.folder_id == folder.id
                    || by_id
                        .get(&count.folder_id)
                        .is_some_and(|other| other.ancestor_ids().contains(&folder.id))
            };
            let level = grants
                .iter()
                .filter(|grant| grant.folder_id == folder.id || folder.ancestor_ids().contains(&grant.folder_id))
                .map(|grant| grant.level)
                .max();

            json!({
                "id": folder.id,
                "name": folder.name,
                "level": level,
                "pages": counts.iter().filter(inside).map(|count| count.total).sum::<i64>(),
            })
        })
        .collect();

    head::merge(Head::new().title("Home"));

    Ok(inertia::render("Home", props! { recent, revealed, starred, shared }))
}

#[derive(db::FromRow)]
struct FolderCount {
    folder_id: Uuid,
    total: i64,
}

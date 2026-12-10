use std::collections::HashMap;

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
    let folder_ids: Vec<Uuid> = folders.iter().map(|folder| folder.id).collect();
    let pages = Page::query()
        .filter(Page::folder_id.is_in(&folder_ids))
        .filter(Page::deleted_at.is_null())
        .get()
        .await?;
    let page = |id: Uuid| pages.iter().find(|page| page.id == id);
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

    let reveals = AuditEvent::query()
        .filter(AuditEvent::actor_id.eq(user.id))
        .filter(AuditEvent::action.eq(AuditEventAction::SecretRevealed))
        .latest(AuditEvent::created_at)
        .limit(50)
        .get()
        .await?;
    let mut seen = Vec::new();
    let revealed: Vec<Value> = reveals
        .iter()
        .filter(|event| {
            let first = !seen.contains(&event.subject_id);
            seen.push(event.subject_id.clone());
            first
        })
        .filter_map(|event| {
            let page_id: Uuid = event.metadata.get("page_id")?.as_str()?.parse().ok()?;
            let page = page(page_id)?;

            Some(json!({
                "secret": event.metadata.get("label"),
                "page": { "id": page.id, "title": page.title },
                "at": event.created_at,
            }))
        })
        .take(RECENT as usize)
        .collect();

    let starred: Vec<Value> = Star::query()
        .filter(Star::user_id.eq(user.id))
        .order_by(Star::created_at)
        .get()
        .await?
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
    let shared: Vec<Value> = folders
        .iter()
        .filter(|folder| folder.parent_id.is_none_or(|parent| !by_id.contains_key(&parent)))
        .map(|folder| {
            let inside = |page: &&Page| {
                page.folder_id == folder.id
                    || by_id
                        .get(&page.folder_id)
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
                "pages": pages.iter().filter(inside).count(),
            })
        })
        .collect();

    head::merge(Head::new().title("Home"));

    Ok(inertia::render("Home", props! { recent, revealed, starred, shared }))
}

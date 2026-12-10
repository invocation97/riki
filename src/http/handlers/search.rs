use std::collections::HashMap;

use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{Folder, Page, PageVisit, Secret, User};

/// How many pages and folders one search answers with.
const LIMIT: u64 = 12;

#[laravel::query]
pub struct Search {
    #[default]
    q: String,
}

/// Pages and folders the user can open whose name, or one of whose secrets' labels, matches the query.
/// Values are never searched. With no query, the pages the user opened last come back instead.
pub async fn index(user: Authenticated<User>, Query(search): Query<Search>) -> laravel::Result<Json<Value>> {
    let folders = Folder::visible_to(&user).await?;
    let ids: Vec<Uuid> = folders.iter().map(|folder| folder.id).collect();
    let q = search.q.trim();

    let pages = if q.is_empty() {
        let visits = PageVisit::query()
            .filter(PageVisit::user_id.eq(user.id))
            .order_by(PageVisit::visited_at.desc())
            .limit(LIMIT)
            .get()
            .await?;
        let visited: Vec<Uuid> = visits.iter().map(|visit| visit.page_id).collect();
        let mut pages = Page::query()
            .filter(Page::id.is_in(&visited))
            .filter(Page::folder_id.is_in(&ids))
            .filter(Page::deleted_at.is_null())
            .get()
            .await?;

        pages.sort_by_key(|page| visited.iter().position(|id| *id == page.id));
        pages
    } else {
        let labelled: Vec<Uuid> = Secret::query()
            .filter(Secret::label.contains(q))
            .filter(Secret::deleted_at.is_null())
            .get()
            .await?
            .iter()
            .map(|secret| secret.page_id)
            .collect();

        Page::query()
            .filter(Page::folder_id.is_in(&ids))
            .filter(Page::deleted_at.is_null())
            .filter(Page::title.contains(q) | Page::id.is_in(&labelled))
            .order_by(Page::title)
            .limit(LIMIT)
            .get()
            .await?
    };

    let names: HashMap<Uuid, &Folder> = folders.iter().map(|folder| (folder.id, folder)).collect();
    let path = |folder: &Folder| path_of(folder, &names);

    let matched_folders: Vec<Value> = if q.is_empty() {
        Vec::new()
    } else {
        let needle = q.to_lowercase();

        folders
            .iter()
            .filter(|folder| folder.name.to_lowercase().contains(&needle))
            .take(LIMIT as usize)
            .map(|folder| json!({ "id": folder.id, "name": folder.name, "path": path(folder) }))
            .collect()
    };

    Ok(Json(json!({
        "pages": pages.iter().map(|page| json!({
            "id": page.id,
            "title": page.title,
            "path": names.get(&page.folder_id).map(|folder| {
                let above = path(folder);
                if above.is_empty() { folder.name.clone() } else { format!("{above} / {}", folder.name) }
            }),
        })).collect::<Vec<_>>(),
        "folders": matched_folders,
    })))
}

/// The names of the folders above this one that the user can open, outermost first: "Infrastructure / Databases".
pub(crate) fn path_of(folder: &Folder, visible: &HashMap<Uuid, &Folder>) -> String {
    folder
        .ancestor_ids()
        .iter()
        .filter_map(|id| visible.get(id).map(|ancestor| ancestor.name.as_str()))
        .collect::<Vec<_>>()
        .join(" / ")
}

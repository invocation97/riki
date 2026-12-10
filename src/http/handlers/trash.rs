use std::collections::HashMap;

use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

use crate::actions::pages::TRASH_DAYS;
use crate::http::handlers::search::path_of;
use crate::models::{Folder, Page, PagePolicy, User};

/// Deleted pages the user could bring back, most recently deleted first.
pub async fn index(user: Authenticated<User>) -> laravel::Result<inertia::Page> {
    let folders = Folder::visible_to(&user).await?;
    let ids: Vec<_> = folders.iter().map(|folder| folder.id).collect();
    let trashed = Page::query()
        .filter(Page::folder_id.is_in(&ids))
        .filter(Page::deleted_at.is_not_null())
        .order_by(Page::deleted_at.desc())
        .get()
        .await?;
    let deleters = User::query()
        .filter(User::id.is_in(trashed.iter().filter_map(|page| page.deleted_by_id).collect::<Vec<_>>()))
        .get()
        .await?;

    let by_id: HashMap<Uuid, &Folder> = folders.iter().map(|folder| (folder.id, folder)).collect();
    let mut pages = Vec::new();

    for page in &trashed {
        if !user.can(PagePolicy::restore, page).await? {
            continue;
        }

        let deleted_at = page.deleted_at.expect("only trashed pages are listed");
        let folder = by_id.get(&page.folder_id);

        pages.push(json!({
            "id": page.id,
            "title": page.title,
            "folder": folder.map(|folder| {
                let above = path_of(folder, &by_id);
                let path = if above.is_empty() { folder.name.clone() } else { format!("{above} / {}", folder.name) };

                json!({ "id": folder.id, "name": folder.name, "path": path })
            }),
            "deleted_at": deleted_at,
            "deleted_by": deleters.iter().find(|deleter| Some(deleter.id) == page.deleted_by_id).map(|deleter| &deleter.name),
            "erased_at": deleted_at.plus(TRASH_DAYS.days()),
        }));
    }

    head::merge(Head::new().title("Trash"));

    Ok(inertia::render("trash/Index", props! { pages, days => TRASH_DAYS }))
}

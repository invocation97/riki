use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::{Value, json};

use crate::actions::pages::TRASH_DAYS;
use crate::http::handlers::search::path_of;
use crate::models::{AccessLevel, Folder, User};

const PER_PAGE: u64 = 50;

/// A trashed page as the list shows it, without its text.
#[derive(db::FromRow)]
struct Trashed {
    id: Uuid,
    title: String,
    folder_id: Uuid,
    deleted_at: Timestamp,
    deleted_by_id: Option<u64>,
}

/// Deleted pages the user could bring back, most recently deleted first.
pub async fn index(user: Authenticated<User>) -> laravel::Result<inertia::Page> {
    let levels = Folder::levels_for(&user).await?;
    // Restoring takes editor access, the same it took to delete.
    let restorable: Vec<Uuid> = levels
        .iter()
        .filter(|(_, level)| *level >= AccessLevel::Editor)
        .map(|(folder, _)| folder.id)
        .collect();
    let folders: Vec<Folder> = levels.into_iter().map(|(folder, _)| folder).collect();

    head::merge(Head::new().title("Trash"));

    Ok(inertia::render(
        "trash/Index",
        props! {
            pages => inertia::scroll_with(async move || {
                let trashed = db::table("pages")
                    .select(["id", "title", "folder_id", "deleted_at", "deleted_by_id"])
                    .filter(col("folder_id").is_in(&restorable))
                    .filter(col("deleted_at").is_not_null())
                    .order_by(col("deleted_at").desc())
                    .order_by(col("id").desc())
                    .paginate::<Trashed>(PER_PAGE)
                    .await?;
                let deleters: Vec<u64> = trashed.items().iter().filter_map(|page| page.deleted_by_id).collect();
                let names: HashMap<u64, String> = User::query()
                    .filter(User::id.is_in(&deleters))
                    .get()
                    .await?
                    .into_iter()
                    .map(|deleter| (deleter.id, deleter.name))
                    .collect();
                let by_id: HashMap<Uuid, &Folder> = folders.iter().map(|folder| (folder.id, folder)).collect();

                Ok::<_, laravel::Error>(trashed.map(|page| listed(&page, &by_id, &names)))
            }),
            days => TRASH_DAYS,
        },
    ))
}

fn listed(page: &Trashed, folders: &HashMap<Uuid, &Folder>, names: &HashMap<u64, String>) -> Value {
    let folder = folders.get(&page.folder_id).map(|folder| {
        let above = path_of(folder, folders);
        let path = if above.is_empty() {
            folder.name.clone()
        } else {
            format!("{above} / {}", folder.name)
        };

        json!({ "id": folder.id, "name": folder.name, "path": path })
    });

    json!({
        "id": page.id,
        "title": page.title,
        "folder": folder,
        "deleted_at": page.deleted_at,
        "deleted_by": page.deleted_by_id.and_then(|id| names.get(&id)),
        "erased_at": page.deleted_at.plus(TRASH_DAYS.days()),
    })
}

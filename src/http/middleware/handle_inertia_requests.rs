use std::collections::HashMap;
use std::sync::Arc;

use laravel::db;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use crate::models::{AccessLevel, Folder, FolderGrant, User};

/// How many pages of each folder the navigation lists before it points to the folder for the rest.
const PAGES_PER_FOLDER: usize = 8;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        // The navigation tree. Nothing is listed until two-factor is set up, since no folder opens before then.
        // It's built once, and only for a page being rendered: autosaves and searches pass through here too.
        let reader = user.clone().filter(|user| user.two_factor_confirmed_at.is_some());
        let tree = Arc::new(OnceCell::new());
        let (pages_tree, pages_reader) = (tree.clone(), reader.clone());

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            folders => inertia::lazy(async move || {
                Ok::<_, laravel::Error>(built(&tree, reader.as_ref()).await?.folders.clone())
            }),
            nav_pages => inertia::lazy(async move || {
                Ok::<_, laravel::Error>(built(&pages_tree, pages_reader.as_ref()).await?.pages.clone())
            }),
            auth => json!({
                "user": user.map(|user| json!({ "id": user.id, "name": user.name, "email": user.email, "role": user.role })),
            }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

#[derive(Default)]
struct Navigation {
    folders: Vec<Value>,
    pages: Vec<Value>,
}

async fn built<'a>(tree: &'a OnceCell<Navigation>, reader: Option<&User>) -> laravel::Result<&'a Navigation> {
    tree.get_or_try_init(async || match reader {
        Some(reader) => navigation(reader).await,
        None => Ok(Navigation::default()),
    })
    .await
}

#[derive(db::FromRow)]
struct NavPage {
    id: Uuid,
    title: String,
    folder_id: Uuid,
    total: i64,
}

/// The folder tree with the first few pages of each folder. Only titles are read, never page text.
/// Each folder carries the user's access to it, so a picker can offer only the places they may add to.
async fn navigation(user: &User) -> laravel::Result<Navigation> {
    let folders = Folder::visible_to(user).await?;

    if folders.is_empty() {
        return Ok(Navigation::default());
    }

    let grants = FolderGrant::query()
        .filter(FolderGrant::user_id.eq(user.id))
        .get()
        .await?;
    let access = |folder: &Folder| {
        if user.is_admin() {
            return Some(AccessLevel::Manager);
        }

        let ancestors = folder.ancestor_ids();

        grants
            .iter()
            .filter(|grant| grant.folder_id == folder.id || ancestors.contains(&grant.folder_id))
            .map(|grant| grant.level)
            .max()
    };

    let ids: Vec<Uuid> = folders.iter().map(|folder| folder.id).collect();
    let limit = PAGES_PER_FOLDER as i64;
    let rows = db::query!(
        "SELECT id, title, folder_id, total FROM (
            SELECT id, title, folder_id,
                row_number() OVER (PARTITION BY folder_id ORDER BY position, title) AS place,
                count(*) OVER (PARTITION BY folder_id) AS total
            FROM pages
            WHERE deleted_at IS NULL AND folder_id IN ({...ids})
        ) AS ranked
        WHERE place <= {limit}
        ORDER BY folder_id, place"
    )
    .select_as::<NavPage>()
    .await?;
    let totals: HashMap<Uuid, i64> = rows.iter().map(|row| (row.folder_id, row.total)).collect();

    Ok(Navigation {
        folders: folders
            .iter()
            .map(|folder| {
                let total = totals.get(&folder.id).copied().unwrap_or(0);

                json!({
                    "id": folder.id,
                    "name": folder.name,
                    "parent_id": folder.parent_id,
                    "more_pages": (total - limit).max(0),
                    "access": access(folder),
                })
            })
            .collect(),
        pages: rows
            .iter()
            .map(|row| json!({ "id": row.id, "title": row.title, "folder_id": row.folder_id }))
            .collect(),
    })
}

use laravel::db::{self, col};
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{AccessLevel, Folder, FolderGrant, User};

/// How many pages of each folder the navigation lists before it points to the folder for the rest.
const PAGES_PER_FOLDER: usize = 8;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        // The navigation tree. Nothing is listed until two-factor is set up, since no folder opens before then.
        let (folders, pages) = match &user {
            Some(user) if user.two_factor_confirmed_at.is_some() => navigation(user).await?,
            _ => (Vec::new(), Vec::new()),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            folders,
            nav_pages => pages,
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

/// The folder tree with the first few pages of each folder. Only titles are read, never page text.
/// Each folder carries the user's access to it, so a picker can offer only the places they may add to.
async fn navigation(user: &User) -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let folders = Folder::visible_to(user).await?;
    let grants = FolderGrant::query()
        .filter(FolderGrant::user_id.eq(user.id))
        .get()
        .await?;
    let access = |folder: &Folder| {
        if user.is_admin() {
            return Some(AccessLevel::Manager);
        }

        grants
            .iter()
            .filter(|grant| grant.folder_id == folder.id || folder.ancestor_ids().contains(&grant.folder_id))
            .map(|grant| grant.level)
            .max()
    };
    let ids: Vec<Uuid> = folders.iter().map(|folder| folder.id).collect();
    let rows: Vec<(Uuid, String, Uuid)> = db::table("pages")
        .select(["id", "title", "folder_id"])
        .filter(col("folder_id").is_in(&ids))
        .filter(col("deleted_at").is_null())
        .order_by("position")
        .order_by("title")
        .get()
        .await?;

    let mut pages = Vec::new();
    let tree = folders
        .iter()
        .map(|folder| {
            let inside: Vec<_> = rows
                .iter()
                .filter(|(_, _, folder_id)| *folder_id == folder.id)
                .collect();

            pages.extend(
                inside
                    .iter()
                    .take(PAGES_PER_FOLDER)
                    .map(|(id, title, folder_id)| json!({ "id": id, "title": title, "folder_id": folder_id })),
            );

            json!({
                "id": folder.id,
                "name": folder.name,
                "parent_id": folder.parent_id,
                "more_pages": inside.len().saturating_sub(PAGES_PER_FOLDER),
                "access": access(folder),
            })
        })
        .collect();

    Ok((tree, pages))
}

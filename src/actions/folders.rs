use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::str::Uuid;

use crate::actions::pages;
use crate::models::{Folder, Page, User};

pub const MAX_DEPTH: u8 = 4;

#[derive(Debug, thiserror::Error, Status)]
pub enum TreeError {
    #[error("Folders can be nested at most {max} levels deep")]
    #[status(422)]
    TooDeep { max: u8 },

    #[error("A folder named \"{name}\" already exists here")]
    #[status(422)]
    NameTaken { name: String },
    #[error("Move or delete what's inside this folder first")]
    #[status(422)]
    NotEmpty,
    #[error(
        "Pages from this folder are still in the trash. An admin can delete it now, or it can go once the trash erases them."
    )]
    #[status(422)]
    TrashNotEmpty,

    #[error("A folder can't go inside itself")]
    #[status(422)]
    IntoItself,
}

pub async fn create(parent: Option<&Folder>, name: &str) -> laravel::Result<Folder> {
    let created = db::transaction(async |_| {
        // The parent as it is now, held still so a move can't change the path this folder takes from it.
        let parent = match parent {
            Some(parent) => Some(locked(&[parent.id]).await?.pop().ok_or_else(|| laravel::abort(404))?),
            None => None,
        };
        let (depth, path) = place_under(parent.as_ref());

        if depth > MAX_DEPTH {
            return Err(TreeError::TooDeep { max: MAX_DEPTH + 1 }.into());
        }

        let parent_id = parent.map(|parent| parent.id);

        let name_taken = Folder::query()
            .filter(Folder::parent_id.eq(parent_id))
            .filter(Folder::name.eq(name))
            .exists()
            .await?;

        if name_taken {
            return Err(TreeError::NameTaken { name: name.to_owned() }.into());
        }

        create!(Folder {
            parent_id,
            name,
            depth,
            path
        })
        .await
    })
    .await;

    // Two requests can pass the check above at the same moment; the unique index settles it.
    match created {
        Err(error) if db::is_unique_violation(&error) => Err(TreeError::NameTaken { name: name.to_owned() }.into()),
        created => created,
    }
}

pub async fn rename(folder: &mut Folder, name: &str) -> laravel::Result<()> {
    let name_taken = Folder::query()
        .filter(Folder::parent_id.eq(folder.parent_id))
        .filter(Folder::name.eq(name))
        .filter(Folder::id.ne(folder.id))
        .exists()
        .await?;

    if name_taken {
        return Err(TreeError::NameTaken { name: name.to_owned() }.into());
    }

    match update!(folder { name }).await {
        Err(error) if db::is_unique_violation(&error) => Err(TreeError::NameTaken { name: name.to_owned() }.into()),
        renamed => renamed.map(|_| ()),
    }
}

/// Moves the folder, with everything inside it, under `parent`, or to the top level when there is none.
/// Access carries downward, so the folder is then open to whoever can open its new parent.
pub async fn move_to(folder: &mut Folder, parent: Option<&Folder>) -> laravel::Result<()> {
    let moved = db::transaction(async |_| {
        // Both ends as they are now, held still. Two moves at once take turns, so the second sees
        // where the first put things and can't close a loop.
        let ids: Vec<Uuid> = std::iter::once(folder.id)
            .chain(parent.map(|parent| parent.id))
            .collect();
        let both = locked(&ids).await?;
        let current = |id: Uuid| {
            both.iter()
                .find(|each| each.id == id)
                .cloned()
                .ok_or_else(|| laravel::abort(404))
        };
        *folder = current(folder.id)?;
        let parent = parent.map(|parent| current(parent.id)).transpose()?;

        if parent
            .as_ref()
            .is_some_and(|parent| parent.id == folder.id || parent.ancestor_ids().contains(&folder.id))
        {
            return Err(TreeError::IntoItself.into());
        }

        let (depth, path) = place_under(parent.as_ref());
        let parent_id = parent.map(|parent| parent.id);
        let inside = format!("{}{}/", folder.path, folder.id);
        // Paths hold only ids and slashes, so a case-sensitive prefix is exact, and it can use the path index.
        let everything_inside = format!("{inside}%");

        // Holding everything inside makes a subfolder being added there wait for the move and take
        // the new path. The lock waits out one added a moment ago, which the read after it then sees.
        Folder::query()
            .filter(Folder::path.like_case_sensitive(&everything_inside))
            .lock_for_update()
            .get()
            .await?;
        let descendants = Folder::query()
            .filter(Folder::path.like_case_sensitive(&everything_inside))
            .get()
            .await?;
        let deepest = descendants
            .iter()
            .map(|descendant| descendant.depth)
            .max()
            .unwrap_or(folder.depth);

        if depth + (deepest - folder.depth) > MAX_DEPTH {
            return Err(TreeError::TooDeep { max: MAX_DEPTH + 1 }.into());
        }

        let name_taken = Folder::query()
            .filter(Folder::parent_id.eq(parent_id))
            .filter(Folder::name.eq(&folder.name))
            .filter(Folder::id.ne(folder.id))
            .exists()
            .await?;

        if name_taken {
            return Err(TreeError::NameTaken {
                name: folder.name.clone(),
            }
            .into());
        }

        let new_inside = format!("{path}{}/", folder.id);
        let old_depth = folder.depth;

        for mut descendant in descendants {
            let path = format!("{new_inside}{}", &descendant.path[inside.len()..]);
            let depth = depth + (descendant.depth - old_depth);

            update!(descendant { path, depth }).await?;
        }

        update!(folder { parent_id, depth, path }).await
    })
    .await;

    match moved {
        Err(error) if db::is_unique_violation(&error) => Err(TreeError::NameTaken {
            name: folder.name.clone(),
        }
        .into()),
        moved => moved.map(|_| ()),
    }
}

pub async fn is_empty(folder: &Folder) -> laravel::Result<bool> {
    let has_children = Folder::query().filter(Folder::parent_id.eq(folder.id)).exists().await?;
    let has_pages = Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .filter(Page::deleted_at.is_null())
        .exists()
        .await?;

    Ok(!has_children && !has_pages)
}

/// Only an empty folder can go, so nothing is ever deleted by accident along with it. Pages from it
/// that are still in the trash would have nowhere to return to, so they're erased with it.
/// Deletes an empty folder and returns how many of its trashed pages were erased with it. Only
/// `erase_trash` lets that happen: those pages' history would otherwise be kept for the full trash period.
pub async fn delete(folder: Folder, erase_trash: bool) -> laravel::Result<u64> {
    let trashed = Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .filter(Page::deleted_at.is_not_null());

    if !erase_trash && trashed.clone().exists().await? {
        return Err(TreeError::TrashNotEmpty.into());
    }

    let deleted = db::transaction(async |_| {
        let erased = if erase_trash { trashed.delete().await? } else { 0 };

        folder.delete().await?;

        Ok(erased)
    })
    .await;

    // Subfolders and live pages hold on to their folder, so the database refuses while anything is
    // left, even something added after the page was loaded.
    match deleted {
        Err(error) if still_referenced(&error) => Err(TreeError::NotEmpty.into()),
        deleted => deleted,
    }
}

/// Whether the database refused a delete because rows still point at the row. PostgreSQL 18 reports
/// a `RESTRICT` foreign key with its own code, `restrict_violation`.
fn still_referenced(error: &laravel::Error) -> bool {
    db::is_foreign_key_violation(error)
        || error
            .downcast_ref::<db::DatabaseError>()
            .and_then(db::DatabaseError::as_server_error)
            .is_some_and(|server| server.code.as_deref() == Some("23001"))
}

/// Where a folder goes under `parent`: its depth and the path of ids above it.
fn place_under(parent: Option<&Folder>) -> (u8, String) {
    match parent {
        Some(parent) => (parent.depth + 1, format!("{}{}/", parent.path, parent.id)),
        None => (0, "/".to_owned()),
    }
}

/// The folders as stored now, locked until the transaction ends. Always locked in id order, so two
/// transactions that want the same folders queue instead of deadlocking.
async fn locked(ids: &[Uuid]) -> laravel::Result<Vec<Folder>> {
    Folder::query()
        .filter(Folder::id.is_in(ids))
        .order_by(Folder::id)
        .lock_for_update()
        .get()
        .await
}

pub async fn create_starter(author: &User) -> laravel::Result<Folder> {
    let folder = create(None, "Getting started").await?;

    pages::create(&folder, "Welcome to Riki", include_str!("welcome.md"), author, None).await?;

    Ok(folder)
}

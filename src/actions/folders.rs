use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};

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

    #[error("A folder can't go inside itself")]
    #[status(422)]
    IntoItself,
}

pub async fn create(parent: Option<&Folder>, name: &str) -> laravel::Result<Folder> {
    let (depth, path) = match parent {
        Some(parent) => (parent.depth + 1, format!("{}{}/", parent.path, parent.id)),
        None => (0, "/".to_owned()),
    };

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

    let created = create!(Folder {
        parent_id,
        name,
        depth,
        path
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
    if parent.is_some_and(|parent| parent.id == folder.id || parent.ancestor_ids().contains(&folder.id)) {
        return Err(TreeError::IntoItself.into());
    }

    let (depth, path) = match parent {
        Some(parent) => (parent.depth + 1, format!("{}{}/", parent.path, parent.id)),
        None => (0, "/".to_owned()),
    };
    let parent_id = parent.map(|parent| parent.id);
    let inside = format!("{}{}/", folder.path, folder.id);
    let descendants = Folder::query().filter(Folder::path.starts_with(&inside)).get().await?;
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

    db::transaction(async |_| {
        for mut descendant in descendants {
            let path = format!("{new_inside}{}", &descendant.path[inside.len()..]);
            let depth = depth + (descendant.depth - old_depth);

            update!(descendant { path, depth }).await?;
        }

        update!(folder { parent_id, depth, path }).await?;

        Ok(())
    })
    .await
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
pub async fn delete(folder: Folder) -> laravel::Result<()> {
    if !is_empty(&folder).await? {
        return Err(TreeError::NotEmpty.into());
    }

    db::transaction(async |_| {
        Page::query().filter(Page::folder_id.eq(folder.id)).delete().await?;

        folder.delete().await
    })
    .await
}

pub async fn create_starter(author: &User) -> laravel::Result<Folder> {
    let folder = create(None, "Getting started").await?;

    pages::create(&folder, "Welcome to Riki", include_str!("welcome.md"), author, None).await?;

    Ok(folder)
}

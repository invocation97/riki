use laravel::db;
use laravel::errors::Status;
use laravel::model::create;

use crate::actions::pages;
use crate::models::{Folder, User};

pub const MAX_DEPTH: u8 = 4;

#[derive(Debug, thiserror::Error, Status)]
pub enum TreeError {
    #[error("Folders can be nested at most {max} levels deep")]
    #[status(422)]
    TooDeep { max: u8 },

    #[error("A folder named \"{name}\" already exists here")]
    #[status(422)]
    NameTaken { name: String },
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

pub async fn create_starter(author: &User) -> laravel::Result<Folder> {
    let folder = create(None, "Getting started").await?;

    pages::create(&folder, "Welcome to Riki", include_str!("welcome.md"), author).await?;

    Ok(folder)
}

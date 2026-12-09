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
}

pub async fn create(parent: Option<&Folder>, name: &str) -> laravel::Result<Folder> {
    let (depth, path) = match parent {
        Some(parent) => (parent.depth + 1, format!("{}{}/", parent.path, parent.id)),
        None => (0, "/".to_owned()),
    };

    if depth > MAX_DEPTH {
        return Err(TreeError::TooDeep { max: MAX_DEPTH + 1 }.into());
    }

    create!(Folder {
        parent_id: parent.map(|parent| parent.id),
        name,
        depth,
        path
    })
    .await
}

pub async fn create_starter(author: &User) -> laravel::Result<Folder> {
    let folder = create(None, "Getting started").await?;

    pages::create(&folder, "Welcome to Riki", include_str!("welcome.md"), author).await?;

    Ok(folder)
}

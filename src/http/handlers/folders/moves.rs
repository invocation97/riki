use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::folders::{self, TreeError};
use crate::models::{Folder, FolderPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Destination {
    /// The new parent, or none for the top level.
    #[validate(exists(Folder::id))]
    parent_id: Option<Uuid>,
}

/// Moves the folder and everything in it under another folder, or to the top level.
pub async fn store(
    user: Authenticated<User>,
    mut folder: Folder,
    Valid(form): Valid<Destination>,
) -> laravel::Result<Redirect> {
    user.authorize(FolderPolicy::update, &folder).await?;

    let parent = match form.parent_id {
        Some(id) => Some(Folder::find_or_fail(id).await?),
        None => None,
    };

    match &parent {
        Some(parent) => user.authorize(FolderPolicy::create_child, parent).await?,
        None => user.authorize(FolderPolicy::create, ()).await?,
    }

    if let Err(error) = folders::move_to(&mut folder, parent.as_ref()).await {
        if error.is::<TreeError>() {
            invalid!(parent_id => error.to_string());
        }

        return Err(error);
    }

    let place = parent.map_or_else(|| "the top level".to_owned(), |parent| parent.name);
    inertia::flash("toast", format!("Moved {} to {place}.", folder.name))?;

    Ok(Redirect::back())
}

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::folders::{self, TreeError};
use crate::models::{Folder, FolderPolicy, Page, PagePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewFolder {
    #[validate(required, max_length(255))]
    name: String,
    parent_id: Option<Uuid>,
}

pub async fn show(user: Authenticated<User>, folder: Folder) -> laravel::Result<inertia::Page> {
    user.authorize(FolderPolicy::view, &folder).await?;

    let children = Folder::query()
        .filter(Folder::parent_id.eq(folder.id))
        .order_by(Folder::position)
        .order_by(Folder::name)
        .get()
        .await?;

    let pages = Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .order_by(Page::position)
        .order_by(Page::title)
        .get()
        .await?;

    let ancestors = folder.ancestors_visible_to(&user).await?;

    Ok(inertia::render(
        "folders/Show",
        props! {
            folder => json!({ "id": folder.id, "name": folder.name, "parent_id": folder.parent_id }),
            ancestors => ancestors.iter().map(|ancestor| json!({ "id": ancestor.id, "name": ancestor.name })).collect::<Vec<_>>(),
            can => json!({
                "create_folder": user.can(FolderPolicy::create_child, &folder).await?,
                "create_page": user.can(PagePolicy::create, &folder).await?,
            }),
            children => children.iter().map(|child| json!({ "id": child.id, "name": child.name })).collect::<Vec<_>>(),
            pages => pages.iter().map(|page| json!({ "id": page.id, "title": page.title })).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewFolder>) -> laravel::Result<Redirect> {
    let parent = match form.parent_id {
        Some(id) => Some(Folder::find_or_fail(id).await?),
        None => None,
    };

    match &parent {
        Some(parent) => user.authorize(FolderPolicy::create_child, parent).await?,
        None => user.authorize(FolderPolicy::create, ()).await?,
    }

    let folder = match folders::create(parent.as_ref(), &form.name).await {
        Err(error) if error.is::<TreeError>() => invalid!(name => error.to_string()),
        result => result?,
    };

    Ok(redirect!(show, &folder))
}

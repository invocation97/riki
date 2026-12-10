use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::audit;
use crate::actions::folders::{self, TreeError};
use crate::http::handlers::dashboard;
use crate::models::{AuditEventAction, Folder, FolderGrant, FolderPolicy, Page, PagePolicy, Secret, SecretKind, User};

pub mod audience;
pub mod grants;
pub mod moves;
pub mod pages;

#[laravel::input]
#[validate(authenticated)]
pub struct NewFolder {
    #[validate(required, max_length(255))]
    name: String,
    parent_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct FolderChanges {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn show(user: Authenticated<User>, folder: Folder) -> laravel::Result<inertia::Page> {
    user.authorize(FolderPolicy::view, &folder).await?;

    let children = Folder::query()
        .filter(Folder::parent_id.eq(folder.id))
        .order_by(Folder::position)
        .order_by(Folder::name)
        .get()
        .await?;
    let below = Folder::query()
        .filter(Folder::path.starts_with(format!("{}{}/", folder.path, folder.id)))
        .get()
        .await?;
    let below_ids: Vec<Uuid> = below.iter().map(|each| each.id).collect();
    let nested_pages = Page::query()
        .filter(Page::folder_id.is_in(&below_ids))
        .filter(Page::deleted_at.is_null())
        .get()
        .await?;

    let pages = Page::query()
        .filter(Page::folder_id.eq(folder.id))
        .filter(Page::deleted_at.is_null())
        .order_by(Page::position)
        .order_by(Page::title)
        .get()
        .await?;
    let page_ids: Vec<Uuid> = pages.iter().map(|page| page.id).collect();
    let secrets = Secret::query()
        .filter(Secret::page_id.is_in(&page_ids))
        .filter(Secret::kind.eq(SecretKind::Secret))
        .filter(Secret::deleted_at.is_null())
        .get()
        .await?;
    let editors = User::query()
        .filter(User::id.is_in(pages.iter().filter_map(|page| page.updated_by_id).collect::<Vec<_>>()))
        .get()
        .await?;

    let can_manage_access = user.can(FolderPolicy::manage_access, &folder).await?;
    let can_delete = user.can(FolderPolicy::delete, &folder).await?;
    let audience = folder.audience().await?;
    let level = if user.is_admin() {
        None
    } else {
        folder.access_for(&user).await?
    };

    head::merge(Head::new().title(&folder.name));

    Ok(inertia::render(
        "folders/Show",
        props! {
            folder => json!({ "id": folder.id, "name": folder.name, "parent_id": folder.parent_id }),
            ancestors => trail(&folder, &user).await?,
            can => json!({
                "create_folder": user.can(FolderPolicy::create_child, &folder).await?,
                "create_page": user.can(PagePolicy::create, &folder).await?,
                "manage_access": can_manage_access,
                "update": user.can(FolderPolicy::update, &folder).await?,
                "delete": can_delete && folders::is_empty(&folder).await?,
                "see_delete": can_delete,
            }),
            access => if can_manage_access { Some(access(&folder).await?) } else { None },
            audience => json!({
                "count": audience.len(),
                "people": audience.iter().take(3).map(|person| &person.name).collect::<Vec<_>>(),
                "level": level,
                "is_admin": user.is_admin(),
            }),
            children => children.iter().map(|child| {
                let pages = nested_pages
                    .iter()
                    .filter(|page| {
                        page.folder_id == child.id
                            || below.iter().any(|each| each.id == page.folder_id && each.ancestor_ids().contains(&child.id))
                    })
                    .count();

                json!({ "id": child.id, "name": child.name, "pages": pages })
            }).collect::<Vec<_>>(),
            pages => pages.iter().map(|page| json!({
                "id": page.id,
                "title": page.title,
                "secrets": secrets.iter().filter(|secret| secret.page_id == page.id).count(),
                "updated_at": page.updated_at,
                "updated_by": editors.iter().find(|editor| Some(editor.id) == page.updated_by_id).map(|editor| &editor.name),
            })).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(user: Authenticated<User>, input: ValidRequest<NewFolder>) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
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

    audit::record(
        &user,
        AuditEventAction::FolderCreated,
        ("folder", folder.id.to_string()),
        json!({ "folder": folder.name, "parent": parent.map(|parent| parent.name) }),
        Some(request.ip()),
    )
    .await?;

    Ok(redirect!(show, &folder))
}

pub async fn update(
    user: Authenticated<User>,
    mut folder: Folder,
    input: ValidRequest<FolderChanges>,
) -> laravel::Result<Redirect> {
    let (form, request) = input.into_parts();
    user.authorize(FolderPolicy::update, &folder).await?;

    let old_name = folder.name.clone();

    if let Err(error) = folders::rename(&mut folder, &form.name).await {
        if error.is::<TreeError>() {
            invalid!(name => error.to_string());
        }

        return Err(error);
    }

    if folder.name != old_name {
        audit::record(
            &user,
            AuditEventAction::FolderRenamed,
            ("folder", folder.id.to_string()),
            json!({ "folder": folder.name, "renamed_from": old_name }),
            Some(request.ip()),
        )
        .await?;
    }

    Ok(redirect!(show, &folder))
}

pub async fn destroy(user: Authenticated<User>, folder: Folder, request: Request) -> laravel::Result<Redirect> {
    user.authorize(FolderPolicy::delete, &folder).await?;

    let parent_id = folder.parent_id;
    let (folder_id, name) = (folder.id, folder.name.clone());

    if let Err(error) = folders::delete(folder).await {
        if error.is::<TreeError>() {
            invalid!(name => error.to_string());
        }

        return Err(error);
    }

    audit::record(
        &user,
        AuditEventAction::FolderDeleted,
        ("folder", folder_id.to_string()),
        json!({ "folder": name }),
        Some(request.ip()),
    )
    .await?;

    inertia::flash("toast", "Folder deleted.")?;

    Ok(match parent_id {
        Some(parent_id) => redirect!(show, parent_id),
        None => redirect!(dashboard::show),
    })
}

/// The breadcrumb trail above a folder, limited to what the user may open.
pub(crate) async fn trail(folder: &Folder, user: &User) -> laravel::Result<Vec<Value>> {
    Ok(folder
        .ancestors_visible_to(user)
        .await?
        .iter()
        .map(|ancestor| json!({ "id": ancestor.id, "name": ancestor.name }))
        .collect())
}

/// Who can open a folder: grants made here, grants inherited from above, and who could still be added.
async fn access(folder: &Folder) -> laravel::Result<Value> {
    let ancestor_ids = folder.ancestor_ids();
    let mut folder_ids = ancestor_ids.clone();
    folder_ids.push(folder.id);

    let grants = FolderGrant::query()
        .filter(FolderGrant::folder_id.is_in(&folder_ids))
        .get()
        .await?;
    let ancestors = Folder::query().filter(Folder::id.is_in(&ancestor_ids)).get().await?;
    let users = User::query()
        .filter(User::removed_at.is_null())
        .order_by(User::name)
        .get()
        .await?;

    let person = |id: u64| {
        users
            .iter()
            .find(|user| user.id == id)
            .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
    };

    let direct: Vec<Value> = grants
        .iter()
        .filter(|grant| grant.folder_id == folder.id)
        .filter_map(|grant| Some(json!({ "id": grant.id, "level": grant.level, "user": person(grant.user_id)? })))
        .collect();

    let inherited: Vec<Value> = grants
        .iter()
        .filter(|grant| grant.folder_id != folder.id)
        .filter_map(|grant| {
            let from = ancestors.iter().find(|ancestor| ancestor.id == grant.folder_id)?;

            Some(json!({ "id": grant.id, "level": grant.level, "user": person(grant.user_id)?, "from": from.name }))
        })
        .collect();

    // Admins can already open everything, so a grant would change nothing for them.
    let candidates: Vec<Value> = users
        .iter()
        .filter(|user| !user.is_admin())
        .filter(|user| {
            !grants
                .iter()
                .any(|grant| grant.folder_id == folder.id && grant.user_id == user.id)
        })
        .filter_map(|user| person(user.id))
        .collect();

    Ok(json!({ "grants": direct, "inherited": inherited, "candidates": candidates }))
}

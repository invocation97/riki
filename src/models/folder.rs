use std::collections::HashMap;

use laravel::{
    Enum,
    auth::{Access, policy},
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::models::{Page, User};

#[model]
pub struct Folder {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub depth: u8,
    pub path: String,
    #[default]
    pub position: u16,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub parent: BelongsTo<Option<Folder>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Folder>,
    #[has_many]
    pub pages: HasMany<Page>,
    #[has_many]
    pub grants: HasMany<FolderGrant>,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, Enum, Eq, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AccessLevel {
    Reader,
    Editor,
    Manager,
}

#[model]
pub struct FolderGrant {
    pub id: u64,
    pub folder_id: Uuid,
    pub user_id: u64,
    pub level: AccessLevel,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub folder: BelongsTo<Folder>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Folder)]
pub struct FolderFactory;

impl FolderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Folder> {
        create!(Folder {
            name: fake.words(2),
            depth: 0,
            path: "/"
        })
    }

    pub fn child_of(self, parent: &Folder) -> Self {
        let parent_id = parent.id;
        let depth = parent.depth + 1;
        let path = format!("{}{}/", parent.path, parent.id);

        self.state(move |folder, _| folder.parent_id(Some(parent_id)).depth(depth).path(&path))
    }

    pub fn root(self) -> Self {
        self.state(|folder, _| folder.depth(0).path("/"))
    }
}

#[factory(FolderGrant)]
pub struct FolderGrantFactory;

impl FolderGrantFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<FolderGrant> {
        create!(FolderGrant {
            folder: Folder::factory(),
            user: User::factory(),
            level: AccessLevel::Reader
        })
    }

    pub fn editor(self) -> Self {
        self.state(|folder_grant, _| folder_grant.level(AccessLevel::Editor))
    }

    pub fn manager(self) -> Self {
        self.state(|folder_grant, _| folder_grant.level(AccessLevel::Manager))
    }
}

impl Folder {
    pub fn ancestor_ids(&self) -> Vec<Uuid> {
        self.path.split('/').filter_map(|id| id.parse().ok()).collect()
    }

    pub async fn access_for(&self, user: &User) -> laravel::Result<Option<AccessLevel>> {
        let mut ids = self.ancestor_ids();
        ids.push(self.id);

        let grants = FolderGrant::query()
            .filter(FolderGrant::user_id.eq(user.id))
            .filter(FolderGrant::folder_id.is_in(&ids))
            .get()
            .await?;

        Ok(grants.into_iter().map(|grant| grant.level).max())
    }

    /// Every folder the user may open, outermost first. Access carries downward, so a grant
    /// on a folder also reveals everything beneath it.
    pub async fn visible_to(user: &User) -> laravel::Result<Vec<Folder>> {
        Ok(Self::levels_for(user)
            .await?
            .into_iter()
            .map(|(folder, _)| folder)
            .collect())
    }

    /// Every folder the user may open with their access to it, outermost first, from one read of
    /// the folders and one of their grants: a list can check each item without asking the database.
    pub async fn levels_for(user: &User) -> laravel::Result<Vec<(Folder, AccessLevel)>> {
        let folders = Folder::query()
            .order_by(Folder::depth)
            .order_by(Folder::position)
            .order_by(Folder::name)
            .get()
            .await?;

        if user.is_admin() {
            return Ok(folders
                .into_iter()
                .map(|folder| (folder, AccessLevel::Manager))
                .collect());
        }

        let granted: HashMap<Uuid, AccessLevel> = FolderGrant::query()
            .filter(FolderGrant::user_id.eq(user.id))
            .get()
            .await?
            .into_iter()
            .map(|grant| (grant.folder_id, grant.level))
            .collect();

        Ok(folders
            .into_iter()
            .filter_map(|folder| {
                let level = folder
                    .ancestor_ids()
                    .iter()
                    .chain([&folder.id])
                    .filter_map(|id| granted.get(id).copied())
                    .max()?;

                Some((folder, level))
            })
            .collect())
    }

    /// Everyone who can open the folder: admins, and whoever has access here or on a folder above.
    pub async fn audience(&self) -> laravel::Result<Vec<User>> {
        let mut ids = self.ancestor_ids();
        ids.push(self.id);

        let granted: Vec<u64> = FolderGrant::query()
            .filter(FolderGrant::folder_id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|grant| grant.user_id)
            .collect();

        Ok(User::query()
            .order_by(User::name)
            .get()
            .await?
            .into_iter()
            .filter(|user| !user.is_removed() && (user.is_admin() || granted.contains(&user.id)))
            .collect())
    }

    /// The folders above this one that the user may open, outermost first.
    pub async fn ancestors_visible_to(&self, user: &User) -> laravel::Result<Vec<Folder>> {
        let ids = self.ancestor_ids();

        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let ancestors = Folder::query()
            .filter(Folder::id.is_in(&ids))
            .order_by(Folder::depth)
            .get()
            .await?;

        if user.is_admin() {
            return Ok(ancestors);
        }

        let granted: Vec<Uuid> = FolderGrant::query()
            .filter(FolderGrant::user_id.eq(user.id))
            .filter(FolderGrant::folder_id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|grant| grant.folder_id)
            .collect();

        // Access carries downward, so everything from the first granted ancestor on is visible.
        Ok(ancestors
            .into_iter()
            .skip_while(|ancestor| !granted.contains(&ancestor.id))
            .collect())
    }
}

pub struct FolderPolicy;

#[policy]
impl FolderPolicy {
    fn before(user: &User) -> Option<bool> {
        user.is_admin().then_some(true)
    }

    pub async fn view(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(_) => Access::allow(),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn create_child(user: &User, parent: &Folder) -> laravel::Result<Access> {
        Ok(match parent.access_for(user).await? {
            Some(level) if level >= AccessLevel::Manager => Access::allow(),
            Some(_) => Access::deny("You need manager access to add folders here."),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn manage_access(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(level) if level >= AccessLevel::Manager => Access::allow(),
            Some(_) => Access::deny("You need manager access to change who can open this folder."),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn update(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(level) if level >= AccessLevel::Manager => Access::allow(),
            Some(_) => Access::deny("You need manager access to rename or move this folder."),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn delete(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(level) if level >= AccessLevel::Manager => Access::allow(),
            Some(_) => Access::deny("You need manager access to delete this folder."),
            None => Access::deny_as_not_found(),
        })
    }

    pub fn create(_user: &User) -> bool {
        false
    }
}

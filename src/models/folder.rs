use laravel::{
    Enum,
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

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, Enum)]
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

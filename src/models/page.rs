use std::collections::HashMap;

use laravel::{
    auth::{Access, policy},
    db::Json,
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};

use crate::models::{AccessLevel, Folder, User};

#[model]
pub struct Page {
    pub id: Uuid,
    pub folder_id: Uuid,
    pub title: String,
    pub body: String,
    #[default]
    pub position: u16,
    /// Counts saves, so an editor can tell when someone else saved since it loaded the page.
    #[default]
    pub revision: i32,
    pub created_by_id: Option<u64>,
    pub updated_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// When the page went to the trash. It's deleted for good once it has been there long enough.
    pub deleted_at: Option<Timestamp>,
    pub deleted_by_id: Option<u64>,

    #[belongs_to]
    pub folder: BelongsTo<Folder>,

    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
    #[belongs_to]
    pub updated_by: BelongsTo<Option<User>>,

    #[has_many]
    pub revisions: HasMany<PageRevision>,
}

impl Page {
    pub fn is_trashed(&self) -> bool {
        self.deleted_at.is_some()
    }
}

#[factory(Page)]
pub struct PageFactory;

impl PageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Page> {
        create!(Page {
            folder: Folder::factory(),
            title: fake.words(3),
            body: fake.paragraphs(2),
        })
    }
}

/// A page as one save left it.
#[model]
pub struct PageRevision {
    pub id: Uuid,
    pub page_id: Uuid,
    /// The page's `revision` this save produced.
    pub number: i32,
    pub title: String,
    pub body: String,
    /// The value each of the page's secrets held at the time, as a secret id to secret version id.
    pub secret_versions: Json<HashMap<Uuid, Uuid>>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    /// The earlier revision this one brought back, when it was a restore.
    pub restored_from: Option<i32>,
    /// What this save did, in a few words, worked out when it was written.
    #[default]
    pub summary: String,

    #[belongs_to]
    pub page: BelongsTo<Page>,
}

/// When someone last opened a page, so Home can list what they read recently.
#[model]
pub struct PageVisit {
    pub id: u64,
    pub user_id: u64,
    pub page_id: Uuid,
    pub visited_at: Timestamp,
}

/// A page someone keeps at hand on Home.
#[model]
pub struct Star {
    pub id: u64,
    pub user_id: u64,
    pub page_id: Uuid,
    pub created_at: Timestamp,
}

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    pub async fn view(user: &User, page: &Page) -> laravel::Result<Access> {
        Ok(match Self::level(user, page).await? {
            Some(_) => Access::allow(),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn update(user: &User, page: &Page) -> laravel::Result<Access> {
        Ok(match Self::level(user, page).await? {
            Some(level) if level >= AccessLevel::Editor => Access::allow(),
            Some(_) => Access::deny("You need editor access to change this page."),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn delete(user: &User, page: &Page) -> laravel::Result<Access> {
        Self::update(user, page).await
    }

    /// Bringing a page back from the trash takes the same access as deleting it did.
    pub async fn restore(user: &User, page: &Page) -> laravel::Result<Access> {
        if !page.is_trashed() {
            return Ok(Access::deny_as_not_found());
        }

        Ok(match Self::folder_level(user, page.folder_id).await? {
            Some(level) if level >= AccessLevel::Editor => Access::allow(),
            Some(_) => Access::deny("You need editor access to restore this page."),
            None => Access::deny_as_not_found(),
        })
    }

    pub async fn create(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match Self::access(user, folder).await? {
            Some(level) if level >= AccessLevel::Editor => Access::allow(),
            Some(_) => Access::deny("You need editor access to add pages here."),
            None => Access::deny_as_not_found(),
        })
    }
}

impl PagePolicy {
    /// A page in the trash is out of reach everywhere but the trash, even for administrators.
    async fn level(user: &User, page: &Page) -> laravel::Result<Option<AccessLevel>> {
        if page.is_trashed() {
            return Ok(None);
        }

        Self::folder_level(user, page.folder_id).await
    }

    async fn folder_level(user: &User, folder_id: Uuid) -> laravel::Result<Option<AccessLevel>> {
        Self::access(user, &Folder::find_or_fail(folder_id).await?).await
    }

    async fn access(user: &User, folder: &Folder) -> laravel::Result<Option<AccessLevel>> {
        if user.is_admin() {
            return Ok(Some(AccessLevel::Manager));
        }

        folder.access_for(user).await
    }
}

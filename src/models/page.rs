use laravel::{
    auth::{Access, policy},
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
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
    pub created_by_id: Option<u64>,
    pub updated_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub folder: BelongsTo<Folder>,

    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
    #[belongs_to]
    pub updated_by: BelongsTo<Option<User>>,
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

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    fn before(user: &User) -> Option<bool> {
        user.is_admin().then_some(true)
    }

    pub async fn create(user: &User, folder: &Folder) -> laravel::Result<Access> {
        Ok(match folder.access_for(user).await? {
            Some(level) if level >= AccessLevel::Editor => Access::allow(),
            Some(_) => Access::deny("You need editor access to add pages here."),
            None => Access::deny_as_not_found(),
        })
    }
}

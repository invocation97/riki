use laravel::{
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};

use crate::models::{Folder, User};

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

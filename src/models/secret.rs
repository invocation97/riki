use laravel::{
    crypt::Encrypted,
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};

use crate::models::{Page, User};

#[model]
pub struct Secret {
    pub id: Uuid,
    pub page_id: Uuid,
    pub label: String,
    #[serde(skip)]
    pub value: Encrypted<String>,
    pub created_by_id: Option<u64>,
    pub updated_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub page: BelongsTo<Page>,

    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
    #[belongs_to]
    pub updated_by: BelongsTo<Option<User>>,
}

#[factory(Secret)]
pub struct SecretFactory;

impl SecretFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Secret> {
        create!(Secret {
            page: Page::factory(),
            label: fake.words(2),
            value: fake.alphanumeric(24)
        })
    }
}

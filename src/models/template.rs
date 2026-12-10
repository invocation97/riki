use laravel::{
    auth::policy,
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};

use crate::models::User;

/// A starting point for new pages, written from scratch or saved from a page. Secret values never travel
/// with it: each secret is a placeholder that asks for a new value.
#[model]
pub struct Template {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub body: String,
    #[default]
    pub revision: i32,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
}

#[factory(Template)]
pub struct TemplateFactory;

impl TemplateFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Template> {
        create!(Template {
            name: format!("{} {}", fake.words(2), fake.alphanumeric(6)),
            body: fake.paragraphs(2),
        })
    }
}

pub struct TemplatePolicy;

#[policy]
impl TemplatePolicy {
    fn before(user: &User) -> Option<bool> {
        user.is_admin().then_some(true)
    }

    pub fn update(user: &User, template: &Template) -> bool {
        template.created_by_id == Some(user.id)
    }

    pub fn delete(user: &User, template: &Template) -> bool {
        template.created_by_id == Some(user.id)
    }
}

use laravel::{
    Enum,
    crypt::Encrypted,
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    str::Uuid,
    time::Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::models::{Page, User};

/// A secret stays masked until someone reveals it, and every reveal is audited. A variable is
/// for the parts of a login that aren't sensitive, such as its URL or username: anyone who can
/// read the page sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SecretKind {
    #[default]
    Secret,
    Variable,
}

#[model]
pub struct Secret {
    pub id: Uuid,
    pub page_id: Uuid,
    #[default]
    pub kind: SecretKind,
    pub label: String,
    #[serde(skip)]
    pub value: Encrypted<String>,
    pub created_by_id: Option<u64>,
    pub updated_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// Removed from its page, but kept so the page's history can still show and bring it back.
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub page: BelongsTo<Page>,

    #[belongs_to]
    pub created_by: BelongsTo<Option<User>>,
    #[belongs_to]
    pub updated_by: BelongsTo<Option<User>>,

    #[has_many]
    pub versions: HasMany<SecretVersion>,
}

impl Secret {
    pub fn is_variable(&self) -> bool {
        self.kind == SecretKind::Variable
    }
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

    pub fn variable(self) -> Self {
        self.state(|secret, _| secret.kind(SecretKind::Variable))
    }
}

/// One value a secret has held. A new one is written each time the value changes.
#[model]
pub struct SecretVersion {
    pub id: Uuid,
    pub secret_id: Uuid,
    /// The secret's kind when this value was set.
    #[default]
    pub kind: SecretKind,
    #[serde(skip)]
    pub value: Encrypted<String>,
    pub created_by_id: Option<u64>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub secret: BelongsTo<Secret>,
}

impl SecretVersion {
    /// Shown to every reader only if it was set as a variable and the secret still is one; a value
    /// set as a secret is revealed like one, even after the secret becomes a variable.
    pub fn is_shown_on(&self, secret: &Secret) -> bool {
        secret.is_variable() && self.kind == SecretKind::Variable
    }
}

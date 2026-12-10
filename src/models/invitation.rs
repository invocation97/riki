use laravel::{
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
    time::{Dates, Timestamp, ToSpan},
};

use crate::models::{Role, User};

#[model]
pub struct Invitation {
    pub id: u64,
    pub email: String,
    pub role: Role,
    pub token_hash: String,
    pub invited_by_id: u64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub invited_by: BelongsTo<User>,
}

impl Invitation {
    pub fn is_expired(&self) -> bool {
        self.expires_at.is_past()
    }

    pub fn is_pending(&self) -> bool {
        self.accepted_at.is_none() && !self.is_expired()
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            email: fake.unique().email(),
            role: Role::Member,
            token_hash: fake.alphanumeric(64),
            invited_by: User::factory(),
            expires_at: fake.future(7.days())
        })
    }

    pub fn admin(self) -> Self {
        self.state(|invitation, _| invitation.role(Role::Admin))
    }

    pub fn expired(self) -> Self {
        self.state(|invitation, fake| invitation.expires_at(fake.past(1.day())))
    }

    pub fn accepted(self) -> Self {
        self.state(|invitation, _| invitation.accepted_at(laravel::now()))
    }
}

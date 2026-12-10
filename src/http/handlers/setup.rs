use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::time::ToSpan;
use laravel::{cache, db, prelude::*};

use crate::actions::folders;
use crate::http::handlers::two_factor_enrollments;
use crate::models::{Role, User};

#[laravel::input]
#[validate(anyone)]
pub struct NewAdmin {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> laravel::Result<Page> {
    ensure_first_run().await?;

    Ok(inertia::render("setup/Create", props! {}))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<NewAdmin>) -> laravel::Result<Redirect> {
    // Two people racing for a fresh install would otherwise both become admins: the second waits
    // here, then finds the first admin and gets a 404.
    let user = cache::lock("setup", 30.seconds())?
        .block(10.seconds())
        .get(async || {
            ensure_first_run().await?;

            db::transaction(async |_| {
                let user = create!(User {
                    name: &form.name,
                    email: &form.email,
                    password: &form.password,
                    role: Role::Admin,
                })
                .await?;

                folders::create_starter(&user).await?;

                Ok(user)
            })
            .await
        })
        .await?;

    auth.login(&user).await?;

    Ok(redirect!(two_factor_enrollments::create))
}

pub async fn is_first_run() -> laravel::Result<bool> {
    Ok(!User::query().exists().await?)
}

async fn ensure_first_run() -> laravel::Result<()> {
    laravel::abort_unless(is_first_run().await?, 404)
}

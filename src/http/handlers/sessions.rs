use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::{setup, two_factor_challenges, two_factor_enrollments};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Response> {
    if setup::is_first_run().await? {
        return Ok(redirect!(setup::create).into_response());
    }

    Ok(inertia::render("auth/Login", props! {}).into_response())
}

pub const ACCESS_REMOVED: &str = "Your access to Riki was removed. Ask an admin if you need it back.";

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip_network());

    // Counted before checking, so a burst of parallel guesses can't all slip in under the limit.
    rate_limit::attempt(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    if user.is_removed() {
        invalid!(email => ACCESS_REMOVED);
    }

    if user.two_factor_confirmed_at.is_none() {
        auth.login(&user).await?;

        return Ok(redirect!(two_factor_enrollments::create));
    }

    two_factor_challenges::begin(&session, &user)?;

    Ok(redirect!(two_factor_challenges::create))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create))
}

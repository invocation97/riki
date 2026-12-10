use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::{sessions, two_factor_enrollments};
use crate::models::User;

/// Signs out anyone whose access was removed, even mid-session, and keeps users who haven't set up
/// two-factor authentication on the enrollment page.
#[middleware]
pub async fn require_two_factor(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    if user.is_removed() {
        auth.logout().await?;

        return Ok(redirect!(sessions::create)
            .with("status", sessions::ACCESS_REMOVED)
            .into_response());
    }

    if user.two_factor_confirmed_at.is_none() {
        return Ok(redirect!(two_factor_enrollments::create).into_response());
    }

    Ok(next.run(request).await)
}

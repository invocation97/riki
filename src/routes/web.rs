use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    dashboard, recovery_codes, sessions, setup, two_factor_challenges, two_factor_enrollments,
};
use crate::http::middleware::require_two_factor;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/setup", setup::create);
        route
            .post("/setup", setup::store)
            .middleware(Throttle::per_minute(5).bucket("setup"));
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/two-factor-challenge", two_factor_challenges::create);
        route.post("/two-factor-challenge", two_factor_challenges::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/two-factor/enroll", two_factor_enrollments::create);
        route.post("/two-factor/enroll", two_factor_enrollments::store);
        route.get("/two-factor/recovery-codes", recovery_codes::show);

        route.middleware(require_two_factor).group(|route| {
            route.get("/", dashboard::show);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

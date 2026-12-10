use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    audit_events, audit_exports, dashboard, folders, invitation_acceptances, invitations, pages, recovery_codes,
    revisions, search, secret_versions, secrets, sessions, setup, templates, trash, two_factor_challenges,
    two_factor_enrollments, users,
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
        route.get("/join/{token}", invitation_acceptances::create);
        route
            .post("/join/{token}", invitation_acceptances::store)
            .middleware(Throttle::per_minute(5).bucket("join"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/two-factor/enroll", two_factor_enrollments::create);
        route.post("/two-factor/enroll", two_factor_enrollments::store);
        route.get("/two-factor/recovery-codes", recovery_codes::show);

        route.middleware(require_two_factor).group(|route| {
            route.get("/", dashboard::show);
            resource!(folders::{show, store, update, destroy});
            resource!(folders::pages::{store, show, update, destroy}).shallow();
            resource!(folders::grants).shallow();
            resource!(folders::audience::{index});
            resource!(folders::moves::{store});
            resource!(pages::moves::{store});
            resource!(pages::restores::{store});
            resource!(pages::revisions::{index});
            resource!(revisions::{show});
            resource!(revisions::restores::{store});
            resource!(pages::secrets::{store, update, destroy}).shallow();
            resource!(pages::stars::{store, destroy}).shallow();
            resource!(pages::templates::{store});
            resource!(secrets::reveals::{store}).middleware(Throttle::per_minute(60).bucket("reveals"));
            resource!(secrets::versions::{index});
            resource!(secret_versions::reveals::{store}).middleware(Throttle::per_minute(60).bucket("reveals"));
            resource!(secret_versions::restores::{store});
            resource!(templates::{index, store, show, update, destroy});
            resource!(search::{index});
            resource!(trash::{index});
            resource!(users::{index, update});
            resource!(users::removal::{store, destroy}).single();
            resource!(invitations::{store, destroy});
            resource!(audit_events::{index});
            resource!(audit_exports::{index});
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

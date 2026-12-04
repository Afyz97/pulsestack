use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, projects, registrations, sessions};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(30).bucket("login"));

        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
    });

    route.middleware(Authenticate).group(|route| {
        route.delete("/logout", sessions::destroy);

        route.get("/dashboard", dashboard::show);

        resource!(projects);
        resource!(projects::monitors).shallow();
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

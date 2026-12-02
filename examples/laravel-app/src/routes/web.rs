use laravel::prelude::*;

use crate::http::handlers::{registrations, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/registrations/create", registrations::create);
    route.post("/registrations", registrations::store);

    route.fallback(async || laravel::abort(404));
}

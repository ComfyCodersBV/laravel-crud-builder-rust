use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::articles;

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/articles"));
    resource!(articles);
}

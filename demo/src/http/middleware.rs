use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            "vue_table_builder_table_translations" => tranquil_tools_table_builder::translations(),
            "vue_crud_builder_translations" => tranquil_tools_crud_builder::translations("en"),
        })
    }
}

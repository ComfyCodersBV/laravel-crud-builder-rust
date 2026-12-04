use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use tranquil_tools_form_builder::FormSettings;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        let settings = FormSettings::current().await;

        Ok(props! {
            "vue_table_builder_table_translations" => tranquil_tools_table_builder::translations(),
            "vue_crud_builder_translations" => tranquil_tools_crud_builder::translations(settings.locale()),
        })
    }
}

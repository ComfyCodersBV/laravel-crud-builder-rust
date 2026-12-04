use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};
use tranquil_tools_crud_builder::{InstallCrudBuilder, MakeCrud};
use tranquil_tools_form_builder::FormBuilderServiceProvider;
use tranquil_tools_table_builder::TableBuilderServiceProvider;

use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(FormBuilderServiceProvider::new());
            providers.add(TableBuilderServiceProvider::new());
        })
        .with_commands(|commands, _| {
            commands.add::<MakeCrud>();
            commands.add::<InstallCrudBuilder>();
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.web(routes::web::routes);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

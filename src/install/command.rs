use std::path::Path;

use laravel::console::{Console, clap};

use crate::command::pages_directory;

use super::{Frontend, MessageLevel, install_frontend};

const SHARED_INDEX_PAGE: &str = "Crud/Index.vue";

#[derive(clap::Parser)]
#[command(
    name = "crud-builder:install",
    about = "Install the CRUD Builder (updates the vite config, tsconfig.json and app.css)"
)]
pub struct InstallCrudBuilder {}

#[laravel::console::command]
impl InstallCrudBuilder {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let base_path = laravel::config().app.base_path.clone();

        for message in install_frontend(&base_path, &Frontend::node_modules())? {
            match message.level {
                MessageLevel::Info => console.info(message.text),
                MessageLevel::Warning => console.warn(message.text),
            }
        }

        console.new_line();
        console.info("CRUD Builder installed successfully.");

        let pages = Path::new("resources/js").join(pages_directory(&base_path));

        if !base_path.join(&pages).join(SHARED_INDEX_PAGE).exists() {
            console.info(format!(
                "To use shared Crud/ pages copy resources/js/pages/Crud of tranquil-tools/laravel-vue-crud-builder to {}/Crud and run `npm run build`.",
                pages.display()
            ));
        }

        Ok(0)
    }
}

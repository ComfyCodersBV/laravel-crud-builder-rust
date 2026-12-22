use std::fs;
use std::path::{Path, PathBuf};

use laravel::console::{Choice, Console, clap};
use laravel::db;

use crate::app_models::{AppModel, DEFAULT_KEY, app_models, module_sources};
use crate::detection::{DetectedSchema, SchemaDetector};
use crate::editable::is_editable_column;
use crate::generator::{
    CONTROLLER_STUB, Crud, EDITING_IDENTIFIERS, FORM_STUB, POLICIES_MODULE, Stubs, TABLE_STUB,
    supports_editing,
};
use crate::resource::{ResourceNames, model_parameter};
use crate::rust_source::{field_identifier, identifiers, is_identifier};

const FAILURE: u8 = 1;
const HANDLERS_DIRECTORY: &str = "src/http/handlers";
const FORMS_DIRECTORY: &str = "src/forms";
const TABLES_DIRECTORY: &str = "src/tables";
const ROUTES_FILE: &str = "src/routes/web.rs";
const PAGES_DIRECTORIES: [&str; 2] = ["pages", "Pages"];
const SHARED_PAGES_DIRECTORY: &str = "Crud";
const PER_RESOURCE: &str = "per-resource";
const SHARED: &str = "shared";
const USER_MODEL: &str = "User";
const MODELS_MODULE: &str = "crate::models";
const MODELS_MODULE_DIRECTORY: &str = "src/models";
const POLICIES_DIRECTORY: &str = "src/policies";

#[derive(clap::Parser)]
#[command(
    name = "make:crud",
    about = "Create a new CRUD resource with handlers, a form, a table and Vue pages"
)]
pub struct MakeCrud {
    #[arg(help = "The name of the resource, such as Article or BlogPost")]
    name: String,
    #[arg(
        short,
        long,
        help = "The model, such as Article (skips the model prompt)"
    )]
    model: Option<String>,
    #[arg(long, help = "Use the shared Crud/ Vue pages")]
    shared: bool,
    #[arg(long, help = "Generate per-resource Vue pages")]
    pages: bool,
    #[arg(
        long,
        help = "Include a delete button on the edit form (skips the prompt)"
    )]
    destroy: bool,
    #[arg(
        long,
        value_name = "COLUMNS",
        num_args = 0..=1,
        help = "Make table columns editable inline: every suitable column, or a comma-separated list"
    )]
    editable: Option<Option<String>>,
    #[arg(short, long, help = "Overwrite existing files")]
    force: bool,
}

#[laravel::console::command]
impl MakeCrud {
    async fn handle(self, console: &mut Console) -> laravel::Result<u8> {
        let base_path = laravel::config().app.base_path.clone();
        let stubs = Stubs::load(&base_path)?;
        let reserved = stubs.identifiers();

        let Some(names) = ResourceNames::parse(&self.name).filter(|names| {
            !generated_names(names)
                .iter()
                .any(|name| reserved.contains(name))
        }) else {
            console.error(format!(
                "The name \"{}\" is not a valid resource name. Use letters, digits and underscores, no Rust keyword and no name the stubs use.",
                self.name
            ));

            return Ok(FAILURE);
        };

        let (model, detect) = self.resolve_model(&names, console).await?;

        if !is_valid_model(&model, &names, &reserved) {
            console.error(format!(
                "The model \"{model}\" is not a valid model name. Use the name of a struct in src/models, no Rust keyword and no name the stubs use."
            ));

            return Ok(FAILURE);
        }

        let models = app_models(&base_path);
        let schema = if detect {
            detect_schema(&model, &models, console).await
        } else {
            None
        };
        let shared_pages = self.resolve_shared_pages(console).await?;
        let destroy = self.resolve_destroy(console).await?;
        let editable_columns = self.resolve_editable_columns(
            schema.as_ref(),
            &models,
            &model,
            stubs.get(TABLE_STUB),
            console,
        );

        if !editable_columns.is_empty() && uses_editing_identifier(&names, &model) {
            console.error(format!(
                "The name \"{}\" or the model \"{model}\" is a name the editable table uses: {}.",
                self.name,
                EDITING_IDENTIFIERS.join(", ")
            ));

            return Ok(FAILURE);
        }
        let policy_module = policy_module(&base_path, &model, &models, &editable_columns, console);

        let crud = Crud {
            names: &names,
            model: &model,
            schema: schema.as_ref(),
            shared_pages,
            destroy,
            editable_columns: &editable_columns,
            policy_module,
        };

        let handlers = Path::new(HANDLERS_DIRECTORY).join(format!("{}.rs", names.handlers_module));

        if base_path.join(&handlers).exists() && !self.force {
            console.error(format!("Handlers [{}] already exist.", handlers.display()));
            console.error("Could not create the handlers - nothing else was generated.");

            return Ok(FAILURE);
        }

        write(
            &base_path,
            &handlers,
            &crud.handlers(stubs.get(CONTROLLER_STUB)),
        )?;
        console.info(format!(
            "Handlers [{}] created successfully.",
            handlers.display()
        ));

        for column in crud.skipped_input_columns() {
            console.warn(format!(
                "Column [{column}] is no Rust identifier - add it to {} by hand.",
                names.input_class
            ));
        }

        self.generate(
            &base_path,
            &Path::new(FORMS_DIRECTORY).join(format!("{}.rs", names.form_module)),
            "Form",
            &crud.form(stubs.get(FORM_STUB)),
            console,
        )?;
        self.generate(
            &base_path,
            &Path::new(TABLES_DIRECTORY).join(format!("{}.rs", names.table_module)),
            "Table",
            &crud.table(stubs.get(TABLE_STUB)),
            console,
        )?;
        self.generate_pages(&base_path, &crud, &stubs, console)?;

        print_registration(&base_path, &names, &model, console);

        Ok(0)
    }
}

impl MakeCrud {
    async fn resolve_model(
        &self,
        names: &ResourceNames,
        console: &mut Console,
    ) -> laravel::Result<(String, bool)> {
        let model = match &self.model {
            Some(model) => model.trim().to_owned(),
            None => console
                .ask("Model")
                .default(names.resource.clone())
                .await?
                .trim()
                .to_owned(),
        };

        if model.is_empty() {
            return Ok((names.resource.clone(), false));
        }

        Ok((model, true))
    }

    async fn resolve_shared_pages(&self, console: &mut Console) -> laravel::Result<bool> {
        if self.shared {
            return Ok(true);
        }

        if self.pages {
            return Ok(false);
        }

        let style = console
            .choice(
                "Which Vue page style?",
                [
                    Choice::new(
                        PER_RESOURCE,
                        "Per-resource - generate Index.vue, Show.vue and Form.vue for this resource",
                    ),
                    Choice::new(
                        SHARED,
                        "Shared - use the Crud/Index.vue, Crud/Show.vue and Crud/Form.vue of the application",
                    ),
                ],
            )
            .default(PER_RESOURCE)
            .await?;

        Ok(style == SHARED)
    }

    async fn resolve_destroy(&self, console: &mut Console) -> laravel::Result<bool> {
        if self.destroy {
            return Ok(true);
        }

        Ok(console
            .confirm("Add a delete button to the edit form?")
            .default(true)
            .await?)
    }

    fn resolve_editable_columns(
        &self,
        schema: Option<&DetectedSchema>,
        models: &[AppModel],
        model: &str,
        table_stub: &str,
        console: &mut Console,
    ) -> Vec<String> {
        let Some(option) = &self.editable else {
            return Vec::new();
        };

        let key = models
            .iter()
            .find(|candidate| candidate.name == model)
            .map_or(DEFAULT_KEY, |found| found.key.as_str());
        let candidates: Vec<String> = schema
            .map(|schema| {
                schema
                    .columns
                    .iter()
                    .filter(|column| is_editable_column(column, key))
                    .map(|column| column.name.clone())
                    .collect()
            })
            .unwrap_or_default();

        let columns = match option {
            None => candidates,
            Some(list) => requested_editable_columns(list, &candidates, console),
        };

        if !columns.is_empty() && !supports_editing(table_stub) {
            console.warn(
                "The table stub has no {{ request }}, {{ editors }}, {{ authorization }} and {{ helpers }} placeholders - every column stays read only.",
            );

            return Vec::new();
        }

        columns
    }

    fn generate(
        &self,
        base_path: &Path,
        path: &Path,
        kind: &str,
        contents: &str,
        console: &mut Console,
    ) -> laravel::Result<()> {
        if base_path.join(path).exists() && !self.force {
            console.warn(format!("{kind} already exists: [{}]", path.display()));

            return Ok(());
        }

        write(base_path, path, contents)?;
        console.info(format!("{kind} [{}] created successfully.", path.display()));

        Ok(())
    }

    fn generate_pages(
        &self,
        base_path: &Path,
        crud: &Crud<'_>,
        stubs: &Stubs,
        console: &mut Console,
    ) -> laravel::Result<()> {
        let pages_directory = Path::new("resources/js").join(pages_directory(base_path));

        if crud.shared_pages {
            let shared = pages_directory
                .join(SHARED_PAGES_DIRECTORY)
                .join("Index.vue");

            if !base_path.join(&shared).exists() {
                console.warn(format!(
                    "Using shared Crud/ Vue pages, but [{}] does not exist yet. Copy the shared pages of tranquil-tools/laravel-vue-crud-builder there.",
                    shared.display()
                ));
            }

            return Ok(());
        }

        for (page, contents) in crud.pages(stubs) {
            let path = pages_directory
                .join(&crud.names.page_directory)
                .join(format!("{page}.vue"));

            if base_path.join(&path).exists() && !self.force {
                console.warn(format!("Vue page already exists: {}", path.display()));

                continue;
            }

            write(base_path, &path, &contents)?;
            console.info(format!(
                "Vue page [{}] created successfully.",
                path.display()
            ));
        }

        Ok(())
    }
}

fn requested_editable_columns(
    option: &str,
    candidates: &[String],
    console: &mut Console,
) -> Vec<String> {
    let requested: Vec<&str> = option
        .split(',')
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .collect();

    for column in &requested {
        if !candidates.iter().any(|candidate| candidate == column) {
            console.warn(format!(
                "Column [{column}] cannot be edited inline - it stays read only."
            ));
        }
    }

    requested
        .into_iter()
        .filter(|column| candidates.iter().any(|candidate| candidate == column))
        .map(str::to_owned)
        .collect()
}

fn policy_module(
    base_path: &Path,
    model: &str,
    models: &[AppModel],
    editable_columns: &[String],
    console: &mut Console,
) -> &'static str {
    if editable_columns.is_empty() {
        return POLICIES_MODULE;
    }

    if !models.iter().any(|candidate| candidate.name == USER_MODEL) {
        console.warn(format!(
            "Model [{USER_MODEL}] not found in src/models - the editable table reads the signed-in user as crate::models::{USER_MODEL}."
        ));
    }

    let policy = format!("{model}Policy");

    if declares_struct(&module_sources(base_path, MODELS_MODULE_DIRECTORY), &policy) {
        return MODELS_MODULE;
    }

    if !declares_struct(&module_sources(base_path, POLICIES_DIRECTORY), &policy) {
        console.warn(format!(
            "Policy [{policy}] not found in src/models or src/policies - the editable table uses {POLICIES_MODULE}::{policy}::update, add it to allow edits."
        ));
    }

    POLICIES_MODULE
}

fn declares_struct(sources: &[String], name: &str) -> bool {
    sources.iter().any(|source| {
        identifiers(source)
            .windows(2)
            .any(|pair| pair[0] == "struct" && pair[1] == name)
    })
}

fn generated_names(names: &ResourceNames) -> [String; 4] {
    [
        names.resource.clone(),
        names.form_class.clone(),
        names.table_class.clone(),
        names.input_class.clone(),
    ]
}

fn uses_editing_identifier(names: &ResourceNames, model: &str) -> bool {
    generated_names(names)
        .iter()
        .map(String::as_str)
        .chain([model, model_parameter(model).as_str()])
        .any(|name| EDITING_IDENTIFIERS.contains(&name))
}

fn is_valid_model(model: &str, names: &ResourceNames, reserved: &[String]) -> bool {
    is_identifier(model)
        && model.starts_with(|first: char| first.is_ascii_uppercase())
        && field_identifier(&model_parameter(model)).is_some()
        && !reserved
            .iter()
            .any(|name| name == model || *name == model_parameter(model))
        && ![&names.form_class, &names.table_class, &names.input_class].contains(&&model.to_owned())
}

async fn detect_schema(
    model: &str,
    models: &[AppModel],
    console: &mut Console,
) -> Option<DetectedSchema> {
    let Some(found) = models.iter().find(|candidate| candidate.name == model) else {
        console.warn(format!(
            "Model [{model}] not found in src/models - generating empty Form/Table."
        ));

        return None;
    };

    let detector = models
        .iter()
        .fold(SchemaDetector::new(), |detector, candidate| {
            detector.model(&candidate.name, &candidate.table)
        });

    let schema = match db::default_connection() {
        Ok(connection) => detector.detect(&connection, &found.table).await,
        Err(error) => Err(error),
    };

    let schema = match schema {
        Ok(schema) => schema,
        Err(error) => {
            console.warn(format!(
                "Could not read schema for [{model}]: {error} - generating empty Form/Table."
            ));

            return None;
        }
    };

    let columns: Vec<String> = schema
        .form_columns()
        .map(|column| {
            let nullable = if column.nullable { ", nullable" } else { "" };

            format!("{} ({}{nullable})", column.name, column.type_name)
        })
        .collect();

    if columns.is_empty() {
        console.warn(format!("No columns detected on [{}].", found.table));

        return Some(schema);
    }

    console.info(format!(
        "Detected {} column(s) on [{}]:",
        columns.len(),
        found.table
    ));

    for column in columns {
        console.line(format!("    - {column}"));
    }

    Some(schema)
}

pub(crate) fn pages_directory(base_path: &Path) -> &'static str {
    PAGES_DIRECTORIES
        .into_iter()
        .find(|directory| base_path.join("resources/js").join(directory).is_dir())
        .unwrap_or(PAGES_DIRECTORIES[0])
}

fn write(base_path: &Path, path: &Path, contents: &str) -> std::io::Result<()> {
    let file = base_path.join(path);

    fs::create_dir_all(file.parent().unwrap_or(base_path))?;
    fs::write(file, contents)
}

fn print_registration(base_path: &Path, names: &ResourceNames, model: &str, console: &mut Console) {
    let modules = [
        (HANDLERS_DIRECTORY, &names.handlers_module),
        (FORMS_DIRECTORY, &names.form_module),
        (TABLES_DIRECTORY, &names.table_module),
    ];

    console.new_line();

    for (directory, module) in modules {
        let parent = parent_module(base_path, directory);

        if declares_module(&base_path.join(&parent), module) {
            continue;
        }

        console.line(format!("Add `pub mod {module};` to {}.", parent.display()));
    }

    let parameters = if names.route_parameter == model_parameter(model) {
        String::new()
    } else {
        format!(
            ".parameters([(\"{}\", \"{}\")])",
            names.handlers_module,
            model_parameter(model)
        )
    };

    console.new_line();
    console.warn(format!("Add to {ROUTES_FILE}:"));
    console.line("    use laravel::routing::resource;");
    console.line(format!(
        "    use crate::http::handlers::{};",
        names.handlers_module
    ));
    console.line(format!(
        "    resource!({}){parameters};",
        names.handlers_module
    ));
    console.new_line();
}

fn parent_module(base_path: &Path, directory: &str) -> PathBuf {
    let file = PathBuf::from(format!("{directory}.rs"));

    if base_path.join(&file).exists() {
        return file;
    }

    Path::new(directory).join("mod.rs")
}

fn declares_module(parent: &Path, module: &str) -> bool {
    fs::read_to_string(parent).is_ok_and(|source| {
        source
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default().trim())
            .any(|line| line.ends_with(&format!("mod {module};")))
    })
}

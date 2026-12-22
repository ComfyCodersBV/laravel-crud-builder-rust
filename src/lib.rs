mod app_models;
mod command;
mod detection;
mod editable;
mod editable_rules;
mod generator;
mod install;
mod naming;
mod resource;
mod rust_source;
mod translations;
mod type_name;

pub use app_models::{AppModel, app_models, models_in};
pub use command::MakeCrud;
pub use detection::{
    DetectedField, DetectedRelation, DetectedSchema, DetectedTableColumn, FORM_EXCLUDED_COLUMNS,
    FieldKind, LABEL_COLUMN_CANDIDATES, SEARCH_COLUMN_CANDIDATES, SchemaColumn, SchemaDetector,
    TABLE_EXCLUDED_COLUMNS, is_decimal_type, is_integer_type, is_relation_column, is_sortable_type,
};
pub use editable_rules::max_characters;
pub use generator::{Crud, InputField, Stubs, page_contents};
pub use install::{
    Frontend, InstallCrudBuilder, InstallMessage, MessageLevel, NpmPackage, install_frontend,
};
pub use resource::ResourceNames;
pub use translations::{TRANSLATIONS_PROP, crud_translation, translate, translations};
pub use type_name::normalize_type_name;

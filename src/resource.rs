use laravel::str::Str;

use crate::naming::{headline, replace_last, studly};
use crate::rust_source::{is_identifier, is_keyword};

const CONTROLLER_SUFFIX: &str = "Controller";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceNames {
    pub resource: String,
    pub plural: String,
    pub handlers_module: String,
    pub route_parameter: String,
    pub route_prefix: String,
    pub page_directory: String,
    pub title: String,
    pub singular_title: String,
    pub form_module: String,
    pub form_class: String,
    pub table_module: String,
    pub table_class: String,
    pub input_class: String,
}

impl ResourceNames {
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        let resource = studly(&replace_last(name.trim(), CONTROLLER_SUFFIX, ""));

        if !is_identifier(&resource) || is_keyword(&resource) {
            return None;
        }

        let plural = resource.plural();
        let handlers_module = plural.snake();
        let form_module = format!("{}_form", resource.snake());
        let table_module = format!("{}_table", resource.snake());

        if [&handlers_module, &resource.snake()]
            .iter()
            .any(|module| is_keyword(module) || !is_identifier(module))
        {
            return None;
        }

        Some(Self {
            route_parameter: handlers_module.singular(),
            route_prefix: plural.kebab(),
            page_directory: studly(&plural),
            title: headline(&plural),
            singular_title: headline(&resource),
            form_class: format!("{resource}Form"),
            table_class: format!("{resource}Table"),
            input_class: format!("{resource}Input"),
            handlers_module,
            form_module,
            table_module,
            plural,
            resource,
        })
    }

    #[must_use]
    pub fn page(&self, page: &str, shared: bool) -> String {
        if shared {
            return format!("Crud/{page}");
        }

        format!("{}/{page}", self.page_directory)
    }
}

#[must_use]
pub fn model_parameter(model: &str) -> String {
    let mut snake = String::with_capacity(model.len() + 4);

    for (index, character) in model.chars().enumerate() {
        if character.is_uppercase() && index > 0 {
            snake.push('_');
        }

        snake.extend(character.to_lowercase());
    }

    snake
}

#[must_use]
pub fn model_table(model: &str) -> String {
    model_parameter(model).plural()
}

#[cfg(test)]
mod tests {
    use super::{ResourceNames, model_parameter, model_table};

    #[test]
    fn it_names_the_parts_of_a_resource() {
        let names = ResourceNames::parse("BlogPostController").unwrap();

        assert_eq!(names.resource, "BlogPost");
        assert_eq!(names.handlers_module, "blog_posts");
        assert_eq!(names.route_parameter, "blog_post");
        assert_eq!(names.route_prefix, "blog-posts");
        assert_eq!(names.page_directory, "BlogPosts");
        assert_eq!(names.form_module, "blog_post_form");
        assert_eq!(names.form_class, "BlogPostForm");
        assert_eq!(names.table_class, "BlogPostTable");
        assert_eq!(names.input_class, "BlogPostInput");
        assert_eq!(names.page("Index", false), "BlogPosts/Index");
        assert_eq!(names.page("Form", true), "Crud/Form");
    }

    #[test]
    fn it_refuses_names_that_are_no_rust_identifier() {
        assert_eq!(
            ResourceNames::parse("blog-post").unwrap().resource,
            "BlogPost"
        );

        for name in [
            "",
            "blog.post",
            "Admin/Post",
            "9lives",
            "Self",
            "Type",
            "Mod",
        ] {
            assert!(ResourceNames::parse(name).is_none(), "{name}");
        }
    }

    #[test]
    fn it_names_the_table_of_a_model_as_the_model_macro_does() {
        assert_eq!(model_parameter("BlogPost"), "blog_post");
        assert_eq!(model_table("BlogPost"), "blog_posts");
        assert_eq!(model_table("Category"), "categories");
        assert_eq!(model_table("Person"), "people");
    }
}

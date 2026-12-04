# Creating Forms

## A form definition

A form is a struct that implements `FormDefinition`. Its `form()` method returns a `FormConfig`:

```rust
use serde_json::json;
use tranquil_tools_form_builder::{Email, FormConfig, FormDefinition, Submit, Text};

pub struct ContactForm;

impl FormDefinition for ContactForm {
    fn form(&self) -> FormConfig {
        FormConfig::new()
            .field(Text::make("name").label("Name").required(true))
            .field(Email::make("email").label("Email").required(true))
            .field(Submit::make().label("Send"))
            .action("/contact")
            .method("POST")
            .fill(json!({ "name": "Ada Lovelace" }))
    }
}
```

This replaces PHP's `AbstractForm` with `fields()` and `configure()`. What PHP passes to `make(...$arguments)` becomes
fields of the struct, such as a model to fill the form with:

```rust
pub struct ArticleForm {
    pub article: Article,
}

impl FormDefinition for ArticleForm {
    fn form(&self) -> FormConfig {
        FormConfig::new()
            .field(Text::make("title").label("Title").required(true))
            .fill(&self.article)
    }
}
```

`FormConfig::make(fields)` builds a form from a list of fields at once. A Rust list holds one type, so a list of
different field types needs `.into()` on each field. `field()` per field is often simpler.

## Rendering

```rust
pub async fn contact(request: Request) -> laravel::Result<Page> {
    let form = ContactForm.render(&request).await?;

    Ok(inertia::render("Contact", props! { form => form }))
}
```

The page renders the props with the `Form` component:

```vue
<script setup lang="ts">
import { Form } from '@form-builder';
import type { FormSchema } from '@form-builder';

defineProps<{ form: FormSchema }>();
</script>

<template>
    <Form :schema="form" />
</template>
```

The props of `<Form>`, such as `remember`, and its events are those of the Vue renderer, see the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-form-builder).

- A `FormDefinition` gives the form an `id` from its type name, as PHP derives it from the class name: `ContactForm`
  becomes `contact_form`. `id` on the form wins.
- `FormConfig::render(&request)` works without a definition too.
- `FormConfig::props(&settings, query)` renders without a request, for tests. `query` is the query string.
- A definition error, such as a reserved field name, comes from `render` and `props` as `Error::Definition`. PHP throws
  it while the form is defined.

## Validating

Validate the request with the same definition:

```rust
pub async fn send(request: Request) -> laravel::Result<Redirect> {
    let values = ContactForm.validate(&request).await?;

    Ok(Redirect::to("/contact"))
}
```

`values` holds the validated values as a JSON map. Invalid input sends the browser back to the form with the messages.
See [Validation](validation.md).

## Form options

The form options of `FormConfig`, sent in the same order as PHP's `jsonSerialize()`:

| Option | Description |
|---|---|
| `id` | The form id. A definition fills it from its type name |
| `action`, `method` | Where and how the form posts |
| `class`, `classes` | CSS classes, as one text or as a list. PHP's `class(array)` is `classes` |
| `locale` | The locale of the renderer. The provider's locale by default |
| `columns` | The number of columns: 1 to 6, or a 12 column grid, as in PHP |
| `fill` | The values of the fields, see [Filling a form](#filling-a-form) |
| `fill_from_query(bool)` | Fill the fields from the query string, see [Filling from the query](#filling-from-the-query) |
| `reset_on_success(bool)` | Clear the form after a successful submit |
| `submit_on_change(bool)` | Submit when a value changes |
| `validate_steps(bool)`, `step_param` | Check each step on the server and keep the step in the url, see [Steps](sections.md#steps) |
| `error_bag` | Put the errors in a named error bag |
| `labels_as_attributes(bool)` | Name fields by their label in messages. Not sent in the props, see [Validation](validation.md#labels-in-messages) |

The props also carry the theme of the provider and schema version `1.20`.

PHP's `columns(null)` and `locale(null)` reset an option. A Rust form is built once, so leave the call out instead.

## Filling a form

`fill` takes any value that serializes to a map, such as `json!`, a struct that implements `Serialize` or a model. A
field with a dotted name, such as `user.name`, gets its value from the nested data. An empty map is sent as `[]`, as PHP
sends an empty array.

## Filling from the query

A `GET` form fills its fields from the query string. Other methods do so when they set `fill_from_query(true)`. This is
how filter forms work.

The query is read as PHP reads it: dots and spaces in a name become `_`, `name[]` becomes a list and `name[key]` a map.
At most 1000 variables are read, like PHP's `max_input_vars`.

The values are not trimmed. A Laravel app runs `TrimStrings` and `ConvertEmptyStringsToNull`, so PHP fills `?count=` as
`null` and `?title=%20x` as `"x"`. Rust fills them as they are sent: `""` and `" x"`.

## The `make:form` command

Register `MakeForm` first, see [Installation](installation.md#registering-makeform). Then:

```shell
cargo run -- make:form ContactForm
```

| Name | File |
|---|---|
| `ContactForm` or `contact_form` | `src/forms/contact_form.rs` |
| `Admin/UserForm` | `src/forms/admin/user_form.rs` |

- The command prints the `pub mod` line to add to the parent module. Laravel Rust has no module discovery.
- `--force` overwrites an existing form. Without it, an existing form prints "Form already exists." and exits with `0`,
  as PHP does.
- An application `stubs/form.stub` replaces the stub of the crate, with `{{ class }}` and `{{ name }}` as in PHP.
- A name that would not compile fails with exit code `1`: a name that is not a Rust identifier, such as `contact-form`,
  a name whose module or folder is a Rust keyword, such as `Type`, and a name the stub uses, such as `Text`,
  `FormConfig` or `Option`.

PHP's `make:form-request` and the `--request` option have no counterpart: Laravel Rust has no form requests. See
[Not Ported Yet](not-ported.md).

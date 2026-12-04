# Form Builder

Forms for [Laravel Rust](https://laravel.com/rust/docs) + Vue 3 + Inertia.js.

`tranquil-tools-form-builder` is the Laravel Rust port of the PHP package
[`tranquil-tools/laravel-form-builder`](https://docs.comfycoders.nl/laravel-vue-form-builder). Define a form in Rust:
its fields, their options and the form options. The crate turns it into the same Inertia props as the PHP package, so
the unchanged Vue renderer [`laravel-vue-form-builder`](https://github.com/ComfyCodersBV/laravel-vue-form-builder)
displays it. The same definition validates the request.

## How it works

- A form is a struct that implements `FormDefinition`. Its `form()` method returns a `FormConfig` with the fields and
  the form options.
- `render(&request)` gives the form props. Pass them to an Inertia page that renders `<Form :schema="form" />`.
- `validate(&request)` validates the request with the rules of the fields. It returns the validated values, or sends
  the browser back to the form with the errors.
- The provider, `FormBuilderServiceProvider`, holds the options that the PHP package reads from its config.

The Vue side is the same as in PHP. Only the way you install it differs, see [Installation](installation.md#vue-side).

## Quick start

```shell
cargo add tranquil-tools-form-builder serde_json
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-form-builder
```

Register the provider (see [Installation](installation.md)), then define a form:

```rust
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;
use tranquil_tools_form_builder::{Email, FormConfig, FormDefinition, Number, Text, Toggle};

pub struct ProfileForm;

impl FormDefinition for ProfileForm {
    fn form(&self) -> FormConfig {
        FormConfig::new()
            .field(Text::make("name").label("Name").required(true).max_length(100))
            .field(Email::make("email").label("Email").required(true))
            .field(Number::make("age").label("Age").min_value(0).max_value(150))
            .field(Toggle::make("public").label("Public profile"))
            .field(Text::make("website").label("Website").when("public", true))
            .action("/profile")
            .method("PUT")
            .columns(2)
            .fill(json!({ "name": "Ada Lovelace" }))
    }
}

pub async fn profile(request: Request) -> laravel::Result<Page> {
    let form = ProfileForm.render(&request).await?;

    Ok(inertia::render("Profile", props! { form => form }))
}

pub async fn update_profile(request: Request) -> laravel::Result<Redirect> {
    let values = ProfileForm.validate(&request).await?;

    Ok(Redirect::to("/profile"))
}
```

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

See [Creating Forms](usage.md) for the rest.

## Parity with PHP

The crate sends the same props as `tranquil-tools/laravel-form-builder` 1.26.10, object key order included, and
validates to the same rules, errors and values. The tests compare it with fixtures dumped from that PHP release, with
0 differences. Where Laravel Rust lacks something PHP uses, the crate works around it, see
[Differences with PHP](differences.md).

## Dependencies

- Rust 1.99+
- [Laravel Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.1.5) with a database driver
- `serde_json`, for `json!` in the definitions
- Inertia.js, Vue 3 and Tailwind CSS v4
- `reka-ui` and `@lucide/vue` (npm)
- [`laravel-vue-form-builder`](https://github.com/ComfyCodersBV/laravel-vue-form-builder) (npm, from GitHub)

For tables, see the [Table Builder](../table-builder/index.md). For a full CRUD resource with a form and a table, see
the [CRUD Builder](../crud-builder/index.md).

The source is on [GitHub](https://github.com/ComfyCodersBV/laravel-form-builder-rust), the crate on
[crates.io](https://crates.io/crates/tranquil-tools-form-builder) and its API docs on
[docs.rs](https://docs.rs/tranquil-tools-form-builder).

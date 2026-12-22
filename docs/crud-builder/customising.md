# Customising Stubs

Each stub is read from `stubs/<name>` in the application first, and falls back to the stub of the crate, as PHP does.
There is no `vendor:publish`: copy the stubs from
[`resources/stubs`](https://github.com/ComfyCodersBV/laravel-crud-builder-rust/tree/main/resources/stubs) of this crate
into `stubs/` of your application to start from.

| Stub | Placeholders |
|---|---|
| `crud-controller.stub` | `{{ imports }}`, `{{ modelClass }}`, `{{ modelVariable }}`, `{{ formClass }}`, `{{ tableClass }}`, `{{ inputClass }}`, `{{ inputFields }}`, `{{ indexPage }}`, `{{ showPage }}`, `{{ formPage }}`, `{{ title }}`, `{{ singularTitle }}`, `{{ destroyRoute }}` |
| `crud-form.stub` | `{{ imports }}`, `{{ class }}`, `{{ properties }}`, `{{ loadedProperties }}`, `{{ fields }}` |
| `crud-table.stub` | `{{ imports }}`, `{{ class }}`, `{{ modelClass }}`, `{{ modelVariable }}`, `{{ handlersModule }}`, `{{ columns }}`, `{{ request }}`, `{{ editors }}`, `{{ authorization }}`, `{{ helpers }}` |
| `index-page.stub`, `show-page.stub`, `form-page.stub` | `{{ resource }}`, `{{ routePrefix }}` |

The file names are those of PHP. `crud-controller.stub` generates the handlers file, as Rust has handlers where PHP has a
controller. There is no request stub, as Laravel Rust has no form requests.

The Rust stubs hold Rust code, so a PHP stub cannot be reused for them. The page stubs are those of PHP, and a page stub
published by the PHP package works as it is. The shipped page stubs use none of their placeholders, but a stub of your
own may.

Handlers generated from a `crud-controller.stub` copied before the translated titles and flash messages keep their
English strings. Copy the `crud_translation` lines from the stub of the crate.

The table stub uses `{{ request }}`, `{{ editors }}`, `{{ authorization }}` and `{{ helpers }}` for the editable columns
of `--editable`. A table stub copied before 0.5.0 does not have them: `--editable` then keeps every column read only and
warns, see [Editable Columns](editable-columns.md#the-table-stub). Without `--editable` they are left empty, and
`{{ request }}` is `_request`.

## Names in the stubs

A resource or model name that appears in the handlers or table stub, such as `Table` or `Request`, fails with exit code
`1`, because the generated code would not compile. The same holds for a model whose variable clashes with a name in
those stubs, such as `Input`, `Inertia` or `Create`.

With editable columns the table also names `Arc`, `Editable`, `can_update`, `max_characters` and `signed_in`, so
`--editable` fails with exit code `1` for a resource or model with one of those names.

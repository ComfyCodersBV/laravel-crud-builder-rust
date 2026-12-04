# Installation

## Cargo

```shell
cargo add tranquil-tools-form-builder serde_json
```

Your application enables the database driver of `laravel-rust`, so no feature is needed there. Only to build the crate
on its own, add one: `cargo add tranquil-tools-form-builder --features sqlite`, or `mysql` or `postgres`.

The crate pins `laravel-rust` to `=0.1.5`, see [Differences with PHP](differences.md#laravel-rust-gaps) for why. It
turns on the `preserve_order` feature of `serde_json`, so the maps you build with `json!` keep their order.

## Registering the provider

Laravel Rust has no package discovery, so the application registers the provider itself:

```rust
use tranquil_tools_form_builder::FormBuilderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(FormBuilderServiceProvider::new());
    })
```

The options of the provider replace the `form-builder` config of the PHP package. See [Configuration](configuration.md).
A form rendered without the provider uses the defaults.

## Setting the locale

Laravel Rust has no application locale. Set it on the provider, `en` by default:

```rust
providers.add(FormBuilderServiceProvider::new().locale("nl"));
```

A form sends this locale to the renderer unless it sets its own with `locale`. The crate bundles the English and Dutch
lines of the PHP package. Other locales fall back to English. It is one locale for the whole application, where PHP
follows the locale of the request. See [Configuration](configuration.md#locale-and-timezone).

## Registering `make:form`

A provider cannot add a console command in Laravel Rust, so the application registers `MakeForm` too:

```rust
use tranquil_tools_form_builder::MakeForm;

Application::configure().with_commands(|commands, _| {
    commands.add::<MakeForm>();
});
```

See [Creating Forms](usage.md#the-makeform-command).

## Vue side

The Vue renderer is the same as in PHP. A Laravel Rust application has no Composer `vendor/` directory, so it installs
the Vue sources from npm. They are not on the npm registry: install them from GitHub. Add `#` and a tag to pin a
version, such as `github:ComfyCodersBV/laravel-vue-form-builder#1.29.4`:

```shell
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-form-builder
```

npm puts the renderer in `node_modules/@tranquil-tools/laravel-vue-form-builder`. The Laravel Vue starter kit already
has the other packages the components import, such as `vue`, `@inertiajs/vue3` and `@vueuse/core`.

This crate has no installer. Add the alias, the TypeScript paths and the Tailwind source by hand, as below. The
[CRUD Builder](../crud-builder/installation.md#installer)'s `crud-builder:install` adds them for you when you use it.

### Vite alias

```ts
import { fileURLToPath } from 'node:url';

export default defineConfig({
    resolve: {
        alias: {
            '@form-builder': fileURLToPath(
                new URL(
                    './node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js',
                    import.meta.url,
                ),
            ),
        },
    },
});
```

### TypeScript paths

For `vue-tsc`, map the same alias in `compilerOptions.paths` of `tsconfig.json`:

```json
"@form-builder": ["./node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/index.ts"],
"@form-builder/*": ["./node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/*"]
```

### Tailwind source

Add an `@source` line to `resources/css/app.css`, so Tailwind scans the components:

```css
@source '../../node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/**/*.vue';
```

Then run `npm run build` (or `npm run dev`).

### Schema version

The crate sends schema version `1.20`. The renderer refuses a schema whose major version it does not implement, so keep
the renderer on a release that renders schema 1.x. The rest of the Vue side, such as events, layouts, translations and
the standalone components, is in the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-form-builder).

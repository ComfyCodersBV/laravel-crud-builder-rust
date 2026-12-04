# Configuration

The PHP package reads its options from `config/form-builder.php`. Laravel Rust has no package config and no
`vendor:publish`, so the options are set on the provider:

```rust
use serde_json::json;
use tranquil_tools_form_builder::FormBuilderServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(
        FormBuilderServiceProvider::new()
            .theme("label", "text-sm font-medium")
            .required_indicator(true)
            .locale("nl")
            .labels_as_attributes(false)
            .timezone("Europe/Amsterdam")
            .date_display_format("DD-MM-YYYY")
            .week_starts_on(1)
            .masked_key_pattern("password|secret|token")
            .money_currency("EUR")
            .translatable_locales(["nl", "en"])
            .translatable_locale_names([("nl", "Nederlands")])
            .wysiwyg_editor("quill")
            .wysiwyg_editor_options("quill", json!({ "theme": "snow" }))
            .wysiwyg_profile("email", ["bold", "italic", "link"])
            .submit_icon("save")
            .recaptcha_default_action("submit")
            .recaptcha_default_score(0.5),
    );
});
```

A form rendered without the provider uses the defaults below.

## Theme and required indicator

| Option | PHP config | Default |
|---|---|---|
| `theme(key, classes)` | A key of `form-builder.theme` | None |
| `required_indicator(bool)` | `form-builder.required_indicator` | `true` |
| `labels_as_attributes(bool)` | `form-builder.validation.label_attributes` | `false` |

- `theme` with an empty text leaves the key out, so the renderer keeps its own default. The keys are sent in the order
  you set them.
- A form's own `labels_as_attributes` wins over the provider. See [Validation](validation.md#labels-in-messages).

## Locale and timezone

| Option | PHP | Default |
|---|---|---|
| `locale` | The application locale | `en` |
| `timezone` | `app.timezone` | `UTC` |

- A form sends the locale as `locale` unless it sets its own. The number field translates its step labels to it.
- Date fields send the timezone as `serverTimezone`, and validation reads dates in it.
- A name that is not an IANA timezone makes `render`, `props` and `validate` of a form with a date, date time or time
  field fail with `Error::Definition`.

## Dates

These are the `form-builder.dates` config. An empty text leaves an option unset.

| Option | PHP config |
|---|---|
| `date_display_format` | `display_format` |
| `date_timezone` | `timezone` |
| `validate_date_bounds(bool)` | `validate_bounds` |
| `week_starts_on` | `week_starts_on` |
| `week_numbers(bool)` | `week_numbers` |
| `marked_dates_url` | `marked_dates_route` |

- `date_timezone` takes an IANA name or `Date::BROWSER_TIMEZONE`. Another value is a definition error, as for
  `timezone`.
- `marked_dates_url` takes a url, such as `/calendar/marked`, where PHP's config takes the name of a route. Laravel Rust
  routes have no names.

## Key value, money and translatable fields

| Option | PHP config | Default |
|---|---|---|
| `masked_key_pattern` | `form-builder.key_value.masked_key_pattern` | See below |
| `money_currency` | `form-builder.money.currency` | `EUR` |
| `translatable_locales` | `form-builder.translatable.locales` | None |
| `translatable_locale_names` | `form-builder.translatable.locale_names` | None |

- The key value fields mask the value of a row whose key matches `masked_key_pattern`, `password|secret|token` by
  default.
- `money_currency` is the currency of a money field that sets none.
- `translatable_locales` are the locales of a translatable field that sets none. `translatable_locale_names` takes
  `(locale, name)` pairs: the names of locales in its validation messages.

## WYSIWYG

These are the `form-builder.wysiwyg` config.

| Option | PHP config |
|---|---|
| `wysiwyg_editor(editor)` | `default-editor` |
| `wysiwyg_editor_options(editor, options)` | `editors.{editor}.options` |
| `wysiwyg_profile(name, features)` | `profiles` |

The defaults are those of the PHP config: the `quill` editor with its toolbar and the `email` profile.
`wysiwyg_editor_options(editor, Value::Null)` removes the options of an editor.

## Buttons

`submit_icon` is `form-builder.submit_icon`, unset by default: the icon of a submit button that sets none.

## reCAPTCHA

| Option | PHP config | Default |
|---|---|---|
| `recaptcha_site_key` | `recaptcha.site_key` | `RECAPTCHA_SITE_KEY` |
| `recaptcha_secret_key` | `recaptcha.secret_key` | `RECAPTCHA_SECRET_KEY` |
| `recaptcha_enabled(bool)` | `recaptcha.enabled` | `RECAPTCHA_ENABLED`, else `true` |
| `recaptcha_default_action` | `recaptcha.default_action` | `submit` |
| `recaptcha_default_score` | `recaptcha.default_score` | `0.5` |

- Without these options the provider reads `RECAPTCHA_SITE_KEY`, `RECAPTCHA_SECRET_KEY` and `RECAPTCHA_ENABLED` from
  the environment, as the PHP config does. A value set on the provider wins.
- `RECAPTCHA_ENABLED` is off for `false`, `(false)`, `0` and an empty value, as Laravel's `env()` reads it.
- The secret key never shows in `Debug` output.

`settings().recaptcha_script()` is PHP's `FormBuilder::recaptchaJs()`. It returns the script tag of Google's
reCAPTCHA v3 with the site key, or an empty text without a site key, with the site key `0` or with reCAPTCHA turned
off. Put it in the page head. See [Buttons and reCAPTCHA](buttons.md#recaptcha).

## Reading the settings

`FormSettings` holds the options of the provider. `FormSettings::current().await` returns the settings of the running
application, or the defaults without the provider. `render` reads them by itself. Pass them to the methods that need
them without a request, such as `props`, `get_rules`, `get_attributes` and `validate_input`.

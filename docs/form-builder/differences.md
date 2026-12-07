# Differences with PHP

`tranquil-tools-form-builder` sends the same props as the PHP package
[`tranquil-tools/laravel-form-builder`](https://docs.comfycoders.nl/laravel-vue-form-builder) and validates the same.
The Rust API follows Rust and Laravel Rust, so it differs where they differ from PHP and Laravel.

## API differences

### Defining forms

- **The definition replaces the form class:** a `FormDefinition` with a `form(&self)` method replaces `AbstractForm`
  with `fields()` and `configure()`. Pass what PHP's `make(...$arguments)` gets as fields of the definition.
- **The config is the provider:** the options of `config/form-builder.php` are set on `FormBuilderServiceProvider`, see
  [Configuration](configuration.md).
- **Definition errors come from `render`:** PHP throws an `InvalidArgumentException` while the form is defined or
  serialized. Rust returns `Error::Definition` from `render` and `props`. An unknown wysiwyg profile also comes from
  `get_rules`.
- **No reset to null:** PHP's `columns(null)` and `locale(null)` reset an option. Rust forms are built once, so leave
  the call out instead.
- **Data is serialized:** `fill` takes any `Serialize` value that serializes to a map, instead of an array or a model.
  An empty map is sent as `[]`.
- **`make:form` writes a module:** `ContactForm` becomes `src/forms/contact_form.rs`, where PHP writes
  `app/Forms/ContactForm.php` in a namespace. See [Creating Forms](usage.md#the-makeform-command).

### Fields

- **Named arguments and defaults become builders:** boolean options take their value, such as `required(true)`.
- **Fields are typed:** an option that does not belong to a field type does not compile. A field always has a name,
  except a button.
- **`if()` is split:** `when(field, value)` takes a value or a list of values, `condition(expression)` a JavaScript
  expression.
- **Help text is split:** `help` escapes its text, `help_html` sends HTML as it is, and `help_text` is `helpText`.
- **Other renames:** `type()` is `input_type`, `removable(true, 'flag')` is `remove_flag("flag")`, `class(array)` on a
  form is `classes`.
- **Numbers are typed:** `min_value` and `max_value` take an integer or a float. A float in a rule is written with 14
  significant digits, without PHP's exponent notation.
- **Options are serialized:** `options`, `option_groups` and `options_for` take any `Serialize` value that serializes to
  a list or a map. Avoid `HashMap` and `HashSet`, their order is random. See
  [Choice Fields](choice-fields.md#options).
- **Choices are typed:** the option methods belong to the `Choice` trait and `inline` to the `Inline` trait.
- **Other choice renames:** `selected(value, label)` and `selected_with_code(value, label, code)`.
  `link(href, label, target)` is `link(href, label).link_target(target)`. `option_label` and `option_value` take the column
  without PHP's default argument. Not calling them keeps `name` and `id`. A tags field's `max` cannot be reset to none.
- **Dates are typed:** `disabled_dates` takes `DisabledDate` values and `marked_dates` takes `MarkedDate` values. Both
  take a `laravel::time::civil::Date` where PHP takes a date object.
- **Empty text instead of null:** `marked_dates_url("")` and a date field's `timezone("")` turn off the provider's
  value. PHP's `timezone(null)` has no counterpart.
- **A url instead of a route:** the provider takes `marked_dates_url("/calendar/marked")` where PHP's config takes the
  name of a route. Laravel Rust routes have no names.
- **Content field options:** `Display::content(Value::Null)` resets the content. `Money::locale("")` names its bounds in
  the application locale, where PHP's `NumberFormatter('')` uses the default locale of ICU. `Translatable::field` takes
  a field, not a class name. `required(bool)` on a translatable field sets its required flag.
- **Sections take a name:** `Section::make("")` and `Step::make("")` send `name: null`. PHP's `Section::make('')` has no
  counterpart. A list of different field types needs `field` per field or `.into()` on each.
- **Current files are split:** `current($url, $name)` is `current(url)` or `current_as(url, name)`. PHP's
  `current(null)` is `current("")`. `accept` takes a list.
- **Buttons take a name apart:** `make()` has no name, `named("archive")` gives one. `label_html` takes the HTML as
  text. `emit` exists only on `Button`.
- **Recaptcha names:** `Recaptcha::make()` is named `g-recaptcha-response`, `Recaptcha::named("captcha")` takes
  another name. `min_score` takes a float.
- **A script instead of a facade:** PHP's `FormBuilder::recaptchaJs()` is `settings().recaptcha_script()`.
- **`FormField::to_schema` is one field on its own:** it renders a field without the condition chain of its form.

### Validation

- **Validation returns a result:** `validate` returns the values or a `ValidationError`, instead of throwing a
  `ValidationException`. See [Validation](validation.md).
- **Files come apart from the values:** `validate_with_files` returns the uploaded files next to the values, in a
  `ValidatedForm`. See [File Uploads](files.md#validating-uploads).
- **Rules are texts in a list:** `rules(["required", "max:5"])`. PHP splits a single `'required|max:5'` text, Rust does
  not. Rule objects are passed as `FieldRule::from(...)`.
- **The rules need the settings:** `get_rules(&settings)` takes the settings, like `get_attributes`.
- **Lists instead of arrays:** `get_rules` and `get_attributes` return lists of pairs, in the order of PHP's arrays.
- **The remove flag reads values:** `removal_requested(field, &values)` takes the values instead of a request.
- **The query is read like PHP:** dots and spaces in a name become `_`, with at most 1000 variables.
- **Query values are not trimmed:** PHP fills `?count=` as `null` and `?title=%20x` as `"x"`, after Laravel's
  `TrimStrings` and `ConvertEmptyStringsToNull`. Rust fills them as they are sent: `""` and `" x"`.
- **Wysiwyg html is not sanitised:** PHP 1.29.0 can clean a wysiwyg field's html after validation, with
  `->sanitize()`, `->sanitizer(config)` or the `form-builder.wysiwyg.sanitize` config, on top of symfony/html-sanitizer.
  The crate has no counterpart and returns the html as it is posted.

## Laravel Rust gaps

These parts of PHP have no Laravel Rust counterpart, so the crate works around them:

- **No package discovery:** the application registers the provider and `MakeForm` itself. A provider cannot add a
  console command.
- **No module discovery:** add the `pub mod` line `make:form` prints yourself.
- **A database driver is needed:** `laravel-rust` with only the `database` feature does not build. That is why this
  crate has the `sqlite`, `mysql` and `postgres` features.
- **No application locale or translator:** the provider sets one locale for the whole application. The crate bundles
  the English and Dutch lines of the PHP package. Other locales fall back to English. The validation messages are
  Laravel's English ones, except those of the date, money and recaptcha rules.
- **No class names:** the form id comes from `std::any::type_name` of the definition.
- **No form requests:** validate in the handler. See [Not Ported Yet](not-ported.md).
- **No string rules:** Laravel Rust's validator takes typed rules, such as `Rule::required()`. The crate translates each
  string rule, with its parameters read as Laravel's `str_getcsv` reads them.
- **No exclusion rules:** the crate evaluates the `exclude_*` rules itself, with Laravel's loose comparison.
- **No type rules for untyped input:** the crate brings its own `numeric`, `integer`, `boolean` and `array` rules, with
  Laravel's messages.
- **Sizes need a type:** the crate measures `min`, `max` and `between` itself, as Laravel does.
- **No date comparison with a literal date:** the crate brings its own `date_format`, `after`, `after_or_equal`,
  `before`, `before_or_equal` and `date_equals` rules. They compare with a date or another field, and read a
  `date_format` of the field first. Their messages show the PHP format, such as `H:i`.
- **No `strtotime`:** the crate reads `Y-m-d`, an optional time `H:i` or `H:i:s` after a space or a `T`, an optional
  zone, a time on its own for today, and `now`, `today`, `midnight`, `tomorrow` and `yesterday`. A zone is an offset
  such as `Z` or `+02:00`, `UTC` or `GMT`, or an IANA name such as `Europe/Amsterdam`. Abbreviations such as `CET` and
  texts such as `next monday` are not read. Out of range dates roll over as in PHP, so `2026-10-00` is 30 September.
  `date_format` reads the format characters `d`, `j`, `m`, `n`, `Y`, `y`, `H`, `G`, `i` and `s`. Another character is a
  definition error.
- **No models or collections as options:** pass rows that serialize to maps.
- **Entry rules are one level deep:** Laravel Rust validates entries with `each_value`. The crate expands deeper
  wildcards, such as `barrels.*.kind`, over the posted values itself, as Laravel's `ValidationRuleParser` does.
- **A cap on expanded rules:** the crate stops at 20,000 expanded fields and fails with a `422`. Laravel Rust refuses
  JSON nested deeper than 128 levels and form keys deeper than 64 levels with a `400`.
- **No dynamic upload input:** Laravel Rust hands out an uploaded file only through a typed struct. The crate decodes the
  request through Laravel Rust's hidden `laravel::validation::__private::Project` trait. That trait is not public API,
  so the crate pins `laravel-rust` to `=0.1.5`. A file posted under a name that is not a file field is ignored.
- **Types by contents:** Laravel Rust uses the `infer` crate where PHP uses `finfo`. Text formats such as SVG and CSV
  are not recognized. See [File Uploads](files.md#file-rules).
- **Upload sizes are limited by the host:** set `LimitUploads` and `LimitBody`, see
  [File Uploads](files.md#upload-limits).
- **A posted upload marker is removed:** the crate marks each uploaded file in the input with a key that starts with a
  NUL character, and removes that key from posted JSON first. A request cannot pose as an upload.
- **No `intl`:** the crate brings the currency symbols and patterns of ICU 74 for `en`, `en-US`, `en-GB`, `nl`, `nl-NL`
  and `nl-BE`. Another locale gets the format PHP uses without `intl`, such as `€1,000.00`. A translatable locale
  without a name is named after its language only for the 23 languages the crate knows, with the application locale in
  English or Dutch. Otherwise it is named by its code in upper case, such as `PT_BR`, as PHP names a locale `intl`
  does not know.
- **No precognition middleware:** `validate` reads the `Precognition` headers itself. Every route that validates a form
  answers a precognitive request, and the handler runs until it calls `validate`.
- **Method spoofing reads `_method` in fewer places:** Laravel Rust's `SpoofMethods` middleware, in the global group by
  default, turns a `POST` into a `PUT`, `PATCH` or `DELETE` from the `X-HTTP-Method-Override` header, from `_method` in
  the query string or in a URL-encoded body within the `LimitBody` limit, and from `_method` in a multipart body only
  when it comes before the first file, within the first 64 KB. It does not read `_method` from a JSON body. The Vue
  renderer sends a form without files with its own method, so that works. Two requests of the renderer arrive as a
  `POST`: the step check of `validate_steps`, which is JSON, and the save of a `PUT` or `PATCH` form with a file, whose
  multipart body has `_method` after the files. Give a form with steps that are checked on the server, or with file
  fields, the method `POST`, or register its route for `POST` as well.
- **The HTTP client needs an application:** the recaptcha rule asks Google through `laravel::http::client`. Outside a
  running application it fails the token. The application must keep its `laravel::http::client::Client` instance, or
  the rule panics.
- **No connect timeout per request:** the recaptcha rule sets a timeout of 5 seconds on its own request, connecting
  included, and leaves the application's client as it is.
- **Fakes are application wide:** `laravel::http::client::fake()` fakes every outgoing request of the application while
  its guard lives.
- **The recaptcha message has the provider locale:** PHP 1.26.6 translates it in the locale of the request.
- **The environment is read in the config phase:** the provider reads `RECAPTCHA_*` in `config` and merges them with its
  own options in `register`. Laravel Rust has no `env()` call from a config file.
- **No Vue option:** `laravel new --rust` scaffolds React only. Set up Vue by hand, see
  [Installation](installation.md#vue-side).

## Parity

The tests render every scenario through the Laravel Rust router and compare the props with fixtures dumped from
`tranquil-tools/laravel-form-builder` 1.31.0, object key order included. They also post every validation input and
compare the rules, the attributes, the error bag, the errors and the validated values. There are no differences.

The scenarios cover every field and form option, conditions and their chains, sections, steps, repeaters, files,
buttons, reCAPTCHA with a faked Google, and the forms of the demo. The pipeline runs them on SQLite, MySQL 8.4 and
PostgreSQL 17.

The PHP fixture validates without Laravel's `ConvertEmptyStringsToNull`, so the scenarios do not post empty texts to a
choice or a tags entry.

The [README](https://github.com/ComfyCodersBV/laravel-form-builder-rust#regenerating-the-php-fixture) explains how to
dump the fixtures again.

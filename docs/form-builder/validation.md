# Validation

## Validating a request

The definition that renders a form also validates it:

```rust
pub async fn update_profile(request: Request) -> laravel::Result<Redirect> {
    let values = ProfileForm.validate(&request).await?;

    Ok(Redirect::to("/profile"))
}
```

`validate` returns the validated values as a JSON map, or a `laravel::validation::ValidationError` instead of throwing a
`ValidationException`:

- Propagate it with `?`. The browser goes back to the form with the messages under the fields.
- Or match `ValidationError::Invalid` to handle the errors yourself.

`FormConfig` has the same `validate`, for a form without a definition. A form with file fields uses
`validate_with_files`, see [File Uploads](files.md#validating-uploads).

What `validate` does, in order:

1. It reads the request input.
2. It uppercases the value of an `uppercase` field, and splits the text of a tags field.
3. It leaves out every field hidden by its condition.
4. It validates the rest and returns the values in the order of the fields.

The simple fields return their values as posted, as PHP's `normalizeValues()` does for them. As in Laravel's
validator, the rules with a `*` come after the other rules, so the values and errors of entries and repeater rows come
after the others.

## Rules

`rules` takes a list:

```rust
Text::make("code").rules(["required", "alpha_num", "max:5"])
```

PHP splits a single `'required|max:5'` text on `|`. Rust does not, except in `file_rules`.

The string rules map onto the rules of Laravel Rust:

`accepted`, `alpha`, `alpha_dash`, `alpha_num`, `array`, `ascii`, `bail`, `between`, `boolean`, `confirmed`, `date`,
`date_format`, `after`, `after_or_equal`, `before`, `before_or_equal`, `date_equals`, `decimal`, `declined`,
`different`, `digits`, `digits_between`, `distinct`, `doesnt_end_with`, `doesnt_start_with`, `email`, `ends_with`,
`extensions`, `exclude`, `exclude_if`, `exclude_unless`, `exclude_with`, `exclude_without`, `file`, `filled`, `gt`,
`gte`, `hex_color`, `image`, `in`, `integer`, `ip`, `ipv4`, `ipv6`, `json`, `list`, `lowercase`, `lt`, `lte`,
`mac_address`, `max`, `max_digits`, `mimes`, `mimetypes`, `min`, `min_digits`, `missing`, `multiple_of`, `not_in`,
`not_regex`, `nullable`, `numeric`, `present`, `prohibited`, `recaptcha`, `regex`, `required`, `required_if`,
`required_unless`, `required_with`, `required_with_all`, `required_without`, `required_without_all`, `same`, `size`,
`sometimes`, `starts_with`, `string`, `timezone`, `ulid`, `uppercase`, `url` and `uuid`.

Some of them work a little differently from what you might expect:

- `date` accepts a time after the date, as Laravel's `date` rule does: `2026-12-07 14:30`, `2026-12-07T14:30`, an ISO
  date time with seconds, a fraction and a `Z` or `+01:00` offset, and a zone name such as `Europe/Amsterdam`. The day
  must be a real calendar day, so `2026-02-30` fails. A text without a date, such as `14:30`, `now` or `tomorrow`,
  fails. `after` and `after_or_equal` compare date times too. This holds since crate 0.4.0.
- `in` on a field with an `array` rule checks every entry of a posted list or map. Each entry must be in the list,
  compared as text, and a nested list fails. Without an `array` rule a list still fails, as in Laravel. This holds
  since crate 0.4.0, so a multiple select or a checkboxes field can use `in`.
- `size:n` measures the value as `min` and `max` do: the number with a `numeric`, `integer` or `decimal` rule, the count
  with an `array` or `list` rule, the kilobytes of an upload, and otherwise the length of the text, also for a number.
  The measure must equal `n`. A `size` without a number is a definition error. This holds since crate 0.5.0.
- `url` and `url:scheme,...` use the pattern of Laravel's `Str::isUrl()` and its message, where Laravel Rust's own `url`
  rule accepts `http` and `https` only. A number, a boolean, a list or a map fails. Write a `+` in a scheme as `\+`.
  This holds since crate 0.5.0.
- `regex:/pattern/modifiers` and `not_regex:/pattern/modifiers` keep the PCRE delimiters and modifiers and give
  Laravel's message. A comma stays part of the pattern, as Laravel reads the whole text after `regex:`. The pattern is
  translated for the `regex` crate, see [Differences with PHP](differences.md#regex-and-url). A pattern the crate cannot
  express, or that PCRE refuses, is a definition error. This holds since crate 0.5.0.
- `required_if:field,value,...` and `required_unless:field,value,...` give Laravel's messages. They compare the posted
  value of the other field as Laravel does: `true` and `false` against a boolean or a field with a `boolean` rule,
  `null` against a missing or null field, and otherwise loosely, so `1` matches `"1"` and `"1.0"`. `required_if`
  passes when the other field is missing. A `*` in the other field name is replaced with the keys of the repeater row,
  as for the `exclude_*` rules. A rule without a field name and a value is a definition error. This holds since crate
  0.4.0.

Another rule makes `validate` fail with `Error::Definition`, a `500`, instead of skipping the rule. See
[Not Ported Yet](not-ported.md) for the rules that are missing.

### Rule objects

Of PHP's rule objects, only the ones of this package are ported: `AvailableDate`, `Charset`, `DateBounds`,
`DependentOption`, `DisabledOption` and `MoneyBounds`. The fields add them by themselves.
Pass one yourself as a `FieldRule`:

```rust
Select::make("post_id").rules([FieldRule::from(DependentOption::new("post_id", "kind", [("income", ["9"])]))])
```

- They serialize to the values PHP's `jsonSerialize()` returns, such as `available_date` and `money_bounds:min,max`.
- Like any rule object of Laravel, they skip a missing value and a blank text.
- `DependentOption` and `DisabledOption` fail with Laravel's `in` message.
- `DependentOption` and `DisabledOption` read an option row's value from `option_value`, then `value`, then its key in a map, see [Choice Fields](choice-fields.md#options).
- `DateBounds` fails an unreadable date with the `date` message and `MoneyBounds` reads every amount the `integer` rule accepts, see [Date and Time](dates.md#validation) and [Money](special-fields.md#money).
- `Charset` is added by `charset()` on a text, email or password field, see
  [Fields](fields.md#text-email-and-password-fields).
- PHP compares rule objects by identity and keeps two equal `DependentOption` objects. Rust compares them by value and
  keeps one. Both validate the same.

## Hidden fields

A field with `when()` gets `exclude_unless` for its own condition and for the chain of fields it depends on. Each
`exclude_unless` appears once, in the order it was first added, also when a field repeats the condition of its section,
step or repeater. A hidden field is left out of the validation and of the validated values.

Laravel Rust has no `exclude_*` rules, so the crate evaluates them against the posted values as Laravel does, with its
loose comparison, before Laravel Rust validates the rest.

## Labels in messages

With labels as attributes, a message names a field by its label, such as "The Name field is required.". Turn it on for
the whole application on the provider, or per form:

```rust
FormConfig::new().labels_as_attributes(true)
```

The validation messages are Laravel's English ones, whatever the locale: Laravel Rust has no translator. Labels as
attributes still name the fields in your own language. The messages of the date, money and recaptcha rules come from the
PHP package, in English and Dutch.

## Field rules

- **Tags fields:** `nullable` unless required, `array`, `max` when the field has a maximum, and the rules of its entries
  under `name.*`: `string`, and `email:rfc` for an `emails` field. A posted text is split on commas, semicolons and line
  breaks. The field returns its entries trimmed, without blanks and duplicates. Its label names its entries in the
  messages, also when labels are not attributes.
- **Number fields:** `min_value`, `max_value` and `unsigned` add `numeric`.
- **Date, time, money and translatable fields:** see [Date and Time](dates.md#validation) and
  [Money, Translatable and WYSIWYG](special-fields.md).
- **Remove flags:** `nullable` and `boolean`, or on a files field with `current_files`, `nullable` and `array` with
  `string` and `in` for the keys of its entries.
- A later field with the same name replaces the rules of an earlier one.

`min`, `max`, `between` and `size` measure as Laravel does: the value with a `numeric`, `integer` or `decimal` rule, the
count with an `array` or `list` rule, an upload in kilobytes, and otherwise the length of the text, also for a number.

## Repeaters

A repeater adds the rules of the fields of a row under `name.*.field`, also the nested rules of a translatable, tags,
files or repeater field, and the fields of a section in the row.

- A field without rules gets an empty rule list, such as `barrels.*.note => []`, so its value stays in the validated
  row.
- A field of a row with `when()` gets `exclude_unless` on the field of the same row, such as
  `exclude_unless:barrels.*.kind,full`, and the conditions of the repeater itself.
- The crate expands the wildcard rules over the posted rows as Laravel does. Every row gets the rules of every field,
  also a row without that field.
- A row comes back with only the fields of the row.
- The fields of a row are prepared and normalized as the fields of the form. A tags field returns its entries, a money
  field an integer or `null`.
- With labels as attributes, the labels of a row are attributes too, such as `barrels.*.kind => Kind`. Without a label,
  a message names the field by its path, such as `barrels.1.weight`.

The crate stops at 20,000 expanded fields, such as 5,000 rows of four fields, and fails with a `422` on the repeater:
"The barrels field has more than 20000 values to validate." Laravel has no such limit.

## Error bags

A form with an `error_bag` puts its errors in that bag. The Inertia `errors` prop and the renderer's `errorBag` work as
in PHP.

## Precognition

`validate` answers a precognitive request, as Laravel's `HandlePrecognitiveRequests` middleware does for PHP. The
renderer uses this to check a step of a form with `validate_steps`. `validate` answers it for every form, with steps or
without.

- A request is precognitive when it has the header `Precognition: true`.
- `validate` then checks only the fields in `Precognition-Validate-Only`. A `*` in a name stands for one key or part of
  one. A field inside a section or step is named by its own name.
- A header longer than 8192 bytes or with more than 1000 names is ignored, so every field is checked. So is a
  precognitive request without the header.
- Invalid fields give `ValidationError::Failed` with a `422`, the errors in the error bag of the form, and the headers
  `Precognition: true` and `Vary: Precognition`.
- Valid fields also give `ValidationError::Failed`, with a `204` and the headers `Precognition: true` and
  `Precognition-Success: true`. A handler that propagates it with `?` stops there.

Laravel does not run the controller of a precognitive request at all. Rust runs the handler up to `validate`. Do not
save, send or change anything before you call `validate`.

## Removing a stored value

A password or file field with `removable(true)` has a remove flag. Read it from the validated values:

```rust
let values = ProfileForm.validate(&request).await?;
let form = ProfileForm.form();

if form.removal_requested("password", &values) {
    // forget the stored password
}
```

- `removal_requested(field, &values)` is PHP's `removalRequested()`. It reads the flag as Laravel's `boolean()` does, or
  on a files field with `current_files`, whether the flag names one of their keys.
- `removed_keys(field, &values)` is PHP's `removedKeys()`: the keys of the current files the flag names, in the order of
  the files.

Both take the field name and the values, where PHP takes a request.

## Validating without a request

`validate_input(&input, &settings)` validates a JSON map without a request, for tests and jobs. It has no files.

```rust
let settings = FormSettings::current().await;
let values = ProfileForm.form().validate_input(&input, &settings).await?;
```

## Reading the rules

- `get_rules(&settings)` is PHP's `getRules()`: every field's rules by name, with `bail` and `exclude_*` first, then the
  presence rules. It returns a list of `(name, rules)` pairs, in the order of PHP's array. It takes the settings, because
  a date field only validates its bounds when the field or the provider asks for it.
- `get_attributes(&settings)` is PHP's `getAttributes()`: the labels by field name when labels are attributes, and the
  attributes a tags or translatable field adds by itself. It returns a list of `(name, label)` pairs. The fields of a
  repeater row follow their repeater with the row prefix, such as `barrels.*.kind`.

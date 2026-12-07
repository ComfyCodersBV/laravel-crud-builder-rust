# Fields

Every field is made with `make`, takes its options as builder methods and is added to the form with `field()`:

```rust
FormConfig::new()
    .field(Text::make("title").label("Title").required(true).max_length(100))
```

Fields are typed: `Text::make("title")` is a `Field<kind::Text>`. An option that does not belong to a field type does
not compile, so a text field has no `options`. A field always has a name, except a button.

Boolean options take their value, such as `required(true)` and `disabled(true)`, where PHP has a named argument with a
default.

## Field types

| Field | Page |
|---|---|
| `Text`, `Textarea`, `Email`, `Password`, `Hidden`, `Number`, `Checkbox`, `Toggle`, `Color` | This page |
| `Select`, `Radio`, `Radios`, `Checkboxes`, `Tags`, `KeyValue` | [Choice Fields](choice-fields.md) |
| `Date`, `DateTime`, `Time` | [Date and Time](dates.md) |
| `Money`, `Translatable`, `Wysiwyg`, `Display` | [Money, Translatable and WYSIWYG](special-fields.md) |
| `Section`, `Step`, `Repeater` | [Sections, Steps and Repeaters](sections.md) |
| `File`, `Files` | [File Uploads](files.md) |
| `Button`, `Submit`, `DeleteButton`, `Recaptcha` | [Buttons and reCAPTCHA](buttons.md) |

## Common options

Every field has the options PHP's `BaseField` sends:

| Option | Description |
|---|---|
| `label`, `hide_label(bool)` | The label, and whether to hide it |
| `placeholder` | The placeholder |
| `help` | Help text below the field. The text is escaped |
| `help_html` | Help as HTML, sent as it is, as PHP does for an `HtmlString` |
| `help_text` | PHP's `helpText` |
| `default` | The value when the form is not filled |
| `disabled(bool)`, `readonly(bool)` | Disable the field, or make it read only |
| `required(bool)` | Add the `required` rule and mark the field |
| `rules` | Validation rules, as a list, see [Validation](validation.md#rules) |
| `mark_required` | Show the required marker or not, whatever the rules say |
| `class`, `wrapper_class`, `input_class` | CSS classes |
| `column_span`, `column_span_full()`, `column_width` | The place of the field in the form's grid |
| `theme` | Theme classes for this field |
| `attributes` | HTML attributes, as `(name, value)` pairs |

- `column_width` takes a CSS length. Another value is a definition error.
- A Vue directive as an attribute is a definition error, as in PHP.
- Reserved field names are a definition error. `RESERVED_FIELD_NAMES` holds them.

The meaning of each option in the renderer is in the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-form-builder).

## Conditional fields

PHP's `if()` has two forms. In Rust they are two methods:

```rust
Text::make("website").label("Website").when("public", true)
Text::make("reason").when("status", json!(["rejected", "on_hold"]))
Text::make("notes").condition("form.country === \"nl\"")
```

- `when(field, values)` shows the field while another field holds the value, or one of a list of values. A list or map
  inside the values is a definition error.
- `condition(expression)` takes a JavaScript expression.
- A field also hides when the field it depends on is hidden, as PHP's condition chain does.
- A hidden field is left out of validation and of the validated values, see
  [Validation](validation.md#hidden-fields).

## Text, email and password fields

| Option | Fields |
|---|---|
| `max_length`, `min_length` | Text, email, password |
| `charset("0-9")` | Text, email, password. Allows only the characters of the class, see below |
| `uppercase(bool)` | Text, email, password. Validation uppercases the value |
| `suggestions` | Text, email, password. A list of values to offer while typing |
| `input_type`, `email()`, `password()` | Text. PHP's `type()` is `input_type` |
| `prepend`, `append`, `tooltip`, `autocomplete` | Text, email, password, number |
| `rows` | Textarea |

`charset("0-9")` sends `charset` and adds the `Charset` rule, as PHP's `Text::charset()` does, since crate 0.4.0:

- The rule serializes to `{"charset": "0-9"}` and fails a value outside `^[0-9]*$` with Laravel's `regex` message.
- An empty value passes, a value that is no text or number fails, and one final line break passes, as PHP's `$` allows.
- A second `charset` replaces the first. A charset that is empty or does not compile is a definition error.
- Laravel Rust has no PCRE, so the crate translates PHP's pattern `/^[0-9]*$/u` for the `regex` crate, as it does for the
  `regex` rule, since crate 0.5.0. `\d`, `\w` and `\s` match Unicode digits, letters and spaces, as with PHP's `u`, a `/`
  is escaped as PHP escapes it, and `[`, `&&`, `--` and `~~` are plain characters. Before 0.5.0 the `regex` crate read
  the class as it is, so `a-z&&0-9` was an intersection.

Password fields also have `stored(bool)`, `removable(bool)` and `remove_flag(flag)`. PHP's `removable(true, 'flag')` is
`remove_flag("flag")`. See [Removing a stored value](validation.md#removing-a-stored-value).

## Number fields

`min_value`, `max_value`, `unsigned()`, `step` and `stepper(bool)`. The step labels are translated to the locale of the
provider.

- `min_value` and `max_value` take an integer or a float.
- `min_value`, `max_value` and `unsigned` add the `numeric` rule, as PHP 1.26.2 does, so the bounds compare numbers.
- A float in a rule, such as `min:1.5`, is written with 14 significant digits as PHP does, but without PHP's exponent
  notation for very large or small numbers.

## Checkbox and toggle fields

- `value` and `false_value`: the values for on and off.
- Checkbox fields: `checkbox_label` and `checked(bool)`.
- Toggle fields: `on(bool)`.

## Hidden and color fields

`Hidden` and `Color` have only the common options.

## Rendering one field

`FormField::to_schema(&settings)` renders one field on its own, without the condition chain of its form, as PHP's
`toSchema()` before the form applies the chain. Render the form for the full props.

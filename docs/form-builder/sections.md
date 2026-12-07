# Sections, Steps and Repeaters

## Sections

A section groups fields under a title:

```rust
Section::make("account")
    .title("Account")
    .description("How we reach you.")
    .columns(2)
    .field(Text::make("name").label("Name").required(true))
    .field(Email::make("email").label("Email").required(true))
```

| Option | Description |
|---|---|
| `title` | The title |
| `description` | A description. The text is escaped |
| `description_html` | A description as HTML, sent as it is, as PHP does for an `HtmlString` |
| `columns` | The columns of the section's grid |
| `field`, `fields` | The fields inside, also other sections |

- `Section::make("")` sends `name: null`, as PHP's `Section::make()` does. PHP's `Section::make('')`, which sends `""`,
  has no counterpart.
- A Rust list holds one type. A list of different field types in `fields` needs `.into()` on each field. `field` per
  field is often simpler.
- A section sends `rules: []`. It is marked required only by `mark_required(true)`, as in PHP.
- The `Container` trait holds the section options.

The fields of a section are value fields of the form. They are filled from the data and the query, validated and
returned as if they stood in the form itself. Separate radios inside a section become one group there.

### Conditional sections

A section takes `when` and `condition` like any field. A field inside a hidden section is hidden too:

- Every field in it gets the `exclude_unless` rules of the section's condition before its own. A field with the same
  condition as its section gets that rule once.
- A field that depends on a field inside a conditional section also inherits the section's condition, as PHP's
  condition chain does.

```rust
Section::make("public_profile")
    .title("Public profile")
    .when("public", true)
    .field(Text::make("website").label("Website").required(true))
```

## Steps

A step is a section of type `step`. The renderer shows the steps one by one, as a wizard:

```rust
FormConfig::new()
    .field(
        Step::make("when")
            .title("When")
            .field(Date::make("arrival").label("Arrival").required(true)),
    )
    .field(
        Step::make("who")
            .title("Who")
            .field(Text::make("guest").label("Name").required(true)),
    )
    .action("/booking")
    .method("POST")
    .validate_steps(true)
    .step_param("step")
```

- `validate_steps(true)` checks each step on the server before the next one. The renderer sends a precognitive request,
  which `validate` answers. See [Validation](validation.md#precognition).
- `step_param("step")` keeps the current step in the url, such as `?step=who`.
- Steps are only checked on a form whose method is not `GET`.
- Laravel Rust's `SpoofMethods` does not read `_method` from a JSON body, so the step check of a `PUT`, `PATCH` or
  `DELETE` form arrives as a `POST`. Give a form whose steps are checked on the server the method `POST`, with a `POST`
  route. See [Differences with PHP](differences.md).

## Repeaters

A repeater holds a list of rows with the same fields:

```rust
Repeater::make("barrels")
    .label("Barrels")
    .add_action_label("Add barrel")
    .min(1)
    .max(5)
    .field(
        Select::make("kind")
            .label("Kind")
            .options(json!({ "full": "Full", "empty": "Empty" }))
            .required(true),
    )
    .field(
        Number::make("weight")
            .label("Weight in kg")
            .when("kind", "full")
            .required(true),
    )
```

| Option | Description |
|---|---|
| `field`, `fields` | The fields of a row |
| `add_action_label` | The label of the add button |
| `item_label` | The label of a row |
| `inline(bool)`, `table(bool)` | Show the rows on one line, or as a table |
| `min`, `max` | The fewest and most rows |
| `addable(bool)`, `deletable(bool)`, `reorderable(bool)` | The row controls |

- A repeater has the `array` rule.
- `min` and `max` add `min:N` and `max:N` after the repeater's own rules, so the server checks the number of rows.
  Setting them again replaces the earlier value.
- The fields of a row follow their own condition chain, within the row. In the example, `weight` depends on `kind` of
  the same row.
- A repeater may hold another repeater, and a section.

How the rows are validated is in [Validation](validation.md#repeaters).

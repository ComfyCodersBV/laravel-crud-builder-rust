# Choice Fields

## Options

Select, radio and checkboxes fields take their choices with `options`:

```rust
Select::make("country")
    .label("Country")
    .options(json!({ "nl": "Netherlands", "be": "Belgium" }))
    .required(true)
```

`options` takes any value that serializes to a list or a map, instead of an array or a `Collection`:

- A map of values to labels, as above. Options given as a map send their `optionOrder`.
- A list of rows. `option_label` and `option_value` name the columns of the label and the value. Without
  them the keys are `name` and `id`, as in PHP.
- A list of your own structs that implement `Serialize`, such as the rows of a query. Laravel Rust has no `Collection`
  and no `Arrayable`, so map models that do not serialize to `json!` rows.

A map whose keys are `0`, `1`, `2` and so on is a list, as in PHP. Another value is a definition error.

A `HashMap` or `HashSet` serializes in a random order, so the options would change order between requests. Use
`json!`, a `Vec` of rows or a map with a fixed order, such as a `BTreeMap` (sorted) or an `IndexMap` (insertion order).

The option methods belong to the `Choice` trait and `inline` to the `Inline` trait.

## Select

| Option | Description |
|---|---|
| `options`, `option_label`, `option_value` | The choices, see [Options](#options) |
| `searchable(bool)` | Filter the options while typing |
| `multiple(bool)` | Select several options |
| `option_groups` | Options in groups |
| `options_for(field, options)` | The options per value of another field |
| `option_code(column)` | The key of a code in the option rows, shown in its own column in front of each label |
| `Select::separator()` | A separator between options |
| `search_url`, `min_search_length` | Search the options on the server |
| `selected(value, label)`, `selected_with_code(value, label, code)` | The stored value with its label, so a server search select shows it without searching |
| `clearable(bool)` | Allow clearing the value |
| `unique_in_repeater(bool)` | In a repeater row, hide the options another row already chose in this field |

- A row with `"disabled": true` is a disabled option. Validation refuses it.
- The value of a row is its `option_value` column, then `value`, then the key of a row in a map, for dependent and
  disabled options alike, as in PHP 1.26.9.
- In `option_groups` and `options_for`, a row in a map without a value sends its key under the `option_value` column,
  such as `{ "id": "7", "name": "Gold" }` for `"7": { "name": "Gold" }`, so the frontend can select it. Separator rows,
  rows in a list and plain options in a map are sent unchanged.
- `unique_in_repeater(true)` sends `uniqueInRepeater`, so the renderer hides an option from a select in a repeater row
  once another row chose it in the same field, as in PHP 1.28.0. The row's own value stays visible. It adds no rule:
  add `distinct` to refuse a value chosen twice. `unique_in_repeater(false)` removes it again.
- `options_for` makes the options depend on another field. Validation accepts only an option of the value the other
  field holds:

```rust
Select::make("city")
    .label("City")
    .options_for(
        "country",
        json!({
            "nl": { "ams": "Amsterdam", "rtm": "Rotterdam" },
            "be": [
                { "id": "bru", "name": "Brussels" },
                { "id": "lie", "name": "Liège", "disabled": true },
            ],
        }),
    )
```

- A select that searches on the server cannot select several options or depend on a field, as in PHP.
- `selected` takes the value as label when the label is empty. `selected(Value::Null, "")` forgets the selection.
- The search, no results, choose and clear labels are translated to the locale of the provider.

## Radio

`Radio` and `Radios` are the same field, as in PHP.

| Option | Description |
|---|---|
| `inline(bool)` | Show the options on one line |
| `value`, `false_value` | A single radio with a value |
| `description` | A description of a separate radio |
| `tiles(bool)` | Show each option as a large card |
| `link(href, label)`, `link_target(target)` | A link with a separate radio. PHP's `link(href, label, target)` is `link(href, label).link_target(target)` |
| `open_links_in_new_tab(bool)` | Open the links in a new tab. `Radio::NEW_TAB` is `_blank` |

- Rows with a `description`, `help`, `disabled` or link are normalized, as in PHP.
- A link with an unsafe scheme, such as `javascript:`, is dropped, as PHP's `isSafeHref()` does. `SafeHref::is_safe()`
  holds that check. It drops control characters and spaces around a link, and tabs and newlines inside it, first, as a
  browser does.
- Separate radios with a `value` and the same name become one `radios` group in the form, at the place of the first
  one. The group keeps a `false` value and leaves out a `null` one, and marks a radio disabled only when its `disabled`
  value is truthy, as in PHP 1.26.9.

## Checkboxes

| Option | Description |
|---|---|
| `inline(bool)` | Show the options on one line |
| `buttons(bool)` | Show the options as pill buttons |
| `columns` | Show the options as rows of a table. Takes `(key, label)` pairs: the key in each option row and its heading |
| `select_all(bool)` | Add "Select all" and "Select none" buttons |

## Tags

| Option | Description |
|---|---|
| `emails(bool)` | Every entry is an email address |
| `suggestions(url)` | Fetch suggestions from this url while typing |
| `max` | The most entries |

- A tags field cannot reset `max` to none.
- Validation splits a posted text on commas, semicolons and line breaks. See [Validation](validation.md#field-rules).

## Key value

| Option | Description |
|---|---|
| `key_label`, `value_label` | The column labels |
| `key_placeholder`, `value_placeholder`, `masked_value_placeholder` | The placeholders |
| `masked_key_pattern` | Mask the value of a row whose key matches. The provider's pattern by default |
| `add_action_label` | The label of the add button |
| `editable_keys(bool)`, `editable_values(bool)` | Whether keys and values can change |
| `addable(bool)`, `deletable(bool)`, `reorderable(bool)` | The row controls |
| `readonly_value_keys` | Keys whose value cannot change |

A key value field has the `array` rule.

The `in` rule checks every entry of a field with an `array` rule, such as a multiple select or a checkboxes field, since
crate 0.4.0. See [Validation](validation.md#rules).

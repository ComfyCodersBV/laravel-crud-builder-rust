# Filters

Filters show in the filter dropdown of the table. Their values live in the `filter` query key, such as
`?filter[category]=office`, or `?products_filter[category]=office` for a table named `products`.

```rust
use tranquil_tools_table_builder::Filter;

let table = table
    .filter(Filter::select("category", [("office", "Office"), ("kitchen", "Kitchen")]))
    .filter(Filter::text("sku").label("SKU"))
    .filter(Filter::select("active", [(1, "Active"), (0, "Inactive")]).default_value("1"));
```

A filter with the key of an earlier one replaces it. These options work on every filter:

| Method | Description |
|---|---|
| `label("SKU")` | The label. Defaults to the key as a headline |
| `default_value("1")` | The value when the request has none |
| `without_no_filter_option()` | Leaves out the option that clears a select filter |
| `no_filter_option_label("All")` | The label of that option, `-` by default |
| `multiple(true)` | Lets a select or callback filter take several values, see [Several values](#several-values) |
| `select_presets([("Action needed", vec![7, 5])])` | Quick choices of a multiple filter, see [Presets](#presets) |

## Select filter

`Filter::select(key, options)` matches rows whose column equals the chosen option. The options are ordered pairs of a key
and a label.

The type of the option keys sets the type the value is bound with, because PostgreSQL does not compare an integer or
boolean column with a text parameter:

- Use integer keys for an integer column, such as `[(1, "Active"), (0, "Inactive")]`.
- Use `bool` keys for a boolean column.
- Use text keys for a text column. One text key makes the whole filter bind text, so do not mix key types.

A value of the wrong type, such as `active=abc` on an integer filter, matches no rows on every database.

## Text filter

`Filter::text(key)` matches rows whose column contains the value. `%`, `_` and `\` match literally.

## Callback filter

`Filter::callback(key, options, closure)` offers options like a select filter, and lets a closure apply the chosen value
to the query:

```rust
use laravel::db::{Builder, col};

let table = table.filter(Filter::callback(
    "stock",
    [("in", "In stock"), ("out", "Sold out")],
    |query: Builder, value: &str| match value {
        "in" => query.filter(col("stock").gt(0)),
        _ => query.filter(col("stock").eq(0)),
    },
));
```

The closure gets the query and the chosen value, and returns the query. It must be `Send + Sync + 'static`.

## Several values

`multiple(true)` on a select or callback filter lets the renderer offer several values at once, like `multiple: true` of
`selectFilter()` and `callbackFilter()` in the PHP package. Every filter sends `multiple` in the props, `false` by
default. On text and date filters `multiple` does nothing.

```rust
use laravel::db::col;
use tranquil_tools_table_builder::Filter;

let table = table
    .filter(
        Filter::select("status", [("open", "Open"), ("in_progress", "In progress"), ("closed", "Closed")])
            .multiple(true)
            .default_value("open,in_progress"),
    )
    .filter(Filter::multiple_callback(
        "skus",
        [("CH-100", "Chair"), ("DK-200", "Desk")],
        |query, _raw, skus| query.filter(col("sku").is_in(skus.to_vec())),
    ));
```

- The value stays one comma separated string in the query, such as `?filter[status]=open,in_progress`. A default value
  can be comma separated too.
- The values are trimmed and matched case sensitively against the option keys. Unknown and empty values are dropped,
  and a value given twice counts once.
- A select filter applies an `in (...)` condition on the known values, bound with the type of the option keys, also on a
  relation column of a [model table](model-tables.md) such as `supplier.name`. Without any known value left it applies
  nothing.
- `Filter::multiple_callback(key, options, closure)` gets the query, the raw value and the known values as `&[String]`.
  It is not called when no value matches a known option. A `Filter::callback` with `multiple(true)` gets the raw value
  only and is skipped the same way. Without `multiple`, a callback filter is called with every value, as before.
- An option key with a comma can never be chosen, so a multiple filter with one makes `render` return
  `Error::Definition`. A single value filter may have such a key.

### Presets

`select_presets(presets)` on a multiple select or callback filter takes label and option value pairs in order, like
`presets:` of `selectFilter()` and `callbackFilter()` in the PHP package. The Vue renderer shows each preset as a pill
above the table that sets the filter to exactly those values.

```rust
let table = table.filter(
    Filter::select("status", [(1, "Open"), (2, "Waiting"), (5, "Review"), (7, "Feedback")])
        .multiple(true)
        .select_presets([("Action needed", vec![7, 5]), ("All open", vec![1, 2])]),
);
```

- The props send `presets` next to the options, a list of `label` and `values`, with the values as strings like the
  option keys and a value given twice once. A filter without presets sends no `presets`.
- A second preset with the same label replaces the first in its place.
- A preset needs a label and at least one value, every value must be one of the option keys, and the filter must be
  multiple. Otherwise `render` returns `Error::Definition`.
- On text and date filters `select_presets` does nothing. Date range filters keep `presets` with `DateRangePreset`.

## Date filter

`Filter::date("released_on")` matches rows on one day. It reads `2026-10-05`.

## Date range filter

```rust
use laravel::time::ToSpan;
use tranquil_tools_table_builder::{DateRangePreset, Filter};

let table = table
    .filter(
        Filter::date_range("released")
            .column("released_on")
            .default_from("2026-01-01"),
    )
    .filter(
        Filter::date_range("period")
            .column("starts_at")
            .end_column("ends_at")
            .timezone("Europe/Amsterdam")
            .presets([
                DateRangePreset::today(),
                DateRangePreset::upcoming(),
                DateRangePreset::past().label("Before now"),
                DateRangePreset::this_week(),
                DateRangePreset::custom("fortnight", |now| {
                    let today = now.start_of_day().ok();
                    let until = today.as_ref().and_then(|today| today.checked_add(2.weeks()).ok());

                    (today, until)
                })
                .label("Next two weeks"),
            ])
            .default_preset("upcoming"),
    );
```

- `Filter::date_range` reads `2026-10-01..2026-10-31`. Either end may be left out: `2026-10-01..` or `..2026-10-31`.
  `..` clears a default.
- A value that is not a real `Y-m-d` date, such as `2026-02-30` or `nonsense`, adds no condition.
- `column` filters another column than the key.
- `default_from`, `default_to` and `default_preset` set the range when the request has none.

`end_column`, `presets`, `week_start`, `default_from`, `default_to` and `default_preset` only change
`Filter::date_range`. On other filters they do nothing, like `column` and `timezone` on a select or text filter.

### Overlapping periods

`end_column` matches records whose period overlaps the range: they start before the range ends and end after it starts,
or have no end.

### Display timezone

`timezone("Europe/Amsterdam")` reads the dates in that timezone and compares the matching moments in UTC. Without a
timezone, end column or preset, the filter compares dates.

- Timezones are IANA names, such as `Europe/Amsterdam`. Offsets such as `+02:00` are not accepted.
- Laravel Rust has no application timezone, so store your date and time columns in UTC.

### Date only columns

`date_only(true)` marks `date` columns, on `Filter::date` and `Filter::date_range`. The filter then compares days in the
display timezone, never moments in UTC, for both `column` and `end_column`.

Both ends of the range, of a preset too, are cut to the start of their day. So `upcoming` counts today's rows and `past`
leaves them out on every database, and a period ending today still overlaps `upcoming`.

PHP finds date only columns by the `date` cast of a model. Rust tables have no casts, so set `date_only(true)` on a
filter over a `date` column. Without it, a preset, timezone or end column compares moments.

### Presets

Presets are offered in the date range dropdown.

| Preset | Range |
|---|---|
| `DateRangePreset::today()` | Today |
| `DateRangePreset::upcoming()` | From now on |
| `DateRangePreset::past()` | Until now |
| `DateRangePreset::this_week()`, `last_week()`, `next_week()` | A week |
| `DateRangePreset::this_month()`, `last_month()`, `next_month()` | A month |
| `DateRangePreset::this_year()` | This year |
| `DateRangePreset::custom(key, closure)` | Your own range |

- `label` gives a preset another label.
- Weeks start on Monday. `.week_start(Weekday::Sunday)`, with `laravel::time::Weekday`, starts them on another day.
- A custom preset gets the current time in the filter's timezone and returns the start and the end of its range, each
  optional.
- A second preset with the same key replaces the first in its place.
- Presets read the time from `laravel::now()`, so a test can move it with `app.travel_to(...)`.

### Definition errors

`render` returns `Error::Definition` for an unknown timezone, a default preset that is not offered, or a custom preset
key that is empty or contains `..`.

### Relation columns

A date filter on a dotted column compares that column as it is, as PHP does. A date filter on a relation column of a
[model table](model-tables.md) is not supported.

# Power Search

`global_search_syntax(true)` reads `key:value` tokens in the [global search](columns.md#global-search) and applies them
as [filters](filters.md), like `withGlobalSearch(syntax: true)` in the PHP package `laravel-table-builder` 1.23.0.
Without it nothing changes. It works whether it comes before or after `with_global_search`.

```rust
use tranquil_tools_table_builder::Filter;

let table = table
    .with_global_search(["name", "email"])
    .global_search_syntax(true)
    .filter(Filter::select("status", [("active", "Active"), ("blocked", "Blocked")]))
    .filter(Filter::select("country_code", [("nl", "Netherlands"), ("be", "Belgium")]).search_key("country"))
    .filter(Filter::number("logins").column("login_count"))
    .filter(Filter::date("joined_at").search_key("joined"))
    .filter(Filter::text("internal_note").without_search_key());
```

With this table a user can type:

```text
status:blocked country:nl,be -status:active logins:>2000 joined:>=2026-01-01 john
```

## Tokens

| Token | Meaning |
|---|---|
| `key:value` | Matches the value |
| `key:a,b` | Matches either value |
| `-key:value` | Excludes the value |
| `key:"two words"` | A value with spaces or commas |

- Tokens combine with AND, also the same key twice.
- The text left over goes to the global search over its columns, through the
  [normalizer](columns.md#normalizing-the-search-value) when there is one.
- A quoted term such as `"status:open"`, a time such as `10:30` and a lone `-word` stay text.
- Tokens apply next to the filter dropdowns: both apply.

## Keys

The key of a token is the search key of a filter, by default its key. Other columns can never be searched this way.

| Method | Description |
|---|---|
| `search_key("country")` | Renames the filter in the syntax |
| `without_search_key()` | Leaves the filter out of the syntax |

- A key holds letters, digits, underscores and dots, and starts with a letter or an underscore.
- A `search_key` that does not fit makes `render` return `Error::Definition`, where PHP throws an
  `InvalidArgumentException`.
- Keys match ignoring case. When two filters have the same key, the later one wins.

## Values per filter

| Filter | Value |
|---|---|
| Select, toggle, callback | An option key or label, ignoring case. A callback filter without options accepts any value |
| Text | Matches like the [text filter](filters.md#text-filter) |
| Number | `42`, `=42`, `>42`, `>=42`, `<42`, `<=42` or `10..50` |
| Date, date range | An ISO date, `today` or `yesterday`, with the same operators and ranges as a number |

`today` and `yesterday` are read in the timezone of the filter, or in UTC without one.

## Excluding values

- An excluded select, text, number or date token also keeps the rows where the column is `NULL`, so `-status:active`
  keeps rows without a status.
- A relation key, such as `supplier.name` on a [model table](model-tables.md), keeps the rows without a matching related
  model.
- A toggle or callback filter is excluded around its callback, see [Callback hooks](#callback-hooks).

## Ignored tokens

A token with an unknown key or value, or a number or date that does not parse, is ignored and the rest still applies.
Each gets a notice, which suggests the closest key or option when one is close enough, such as
`Unknown filter "catgory". Did you mean "category"?`. A token without a value, such as `status:`, is ignored without a
notice.

## Callback hooks

`Filter::callback` and `Filter::multiple_callback` take two hooks for the syntax, like `validateUsing` and `applyUsing`
of `callbackFilter()` in the PHP package:

```rust
use laravel::db::col;

let table = table.filter(
    Filter::callback("company", Vec::<(&str, &str)>::new(), |query, value| {
        query.filter(col("company").contains(value))
    })
    .validate_using(|value| match value.strip_prefix('#') {
        Some(digits) if !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) => Ok(()),
        _ => Err(Some("Use # and a number.".to_owned())),
    })
    .apply_using(|query, value, negated| {
        let id: i64 = value.trim_start_matches('#').parse().unwrap_or_default();

        if negated {
            return query.filter(col("id").ne(id));
        }

        query.filter(col("id").eq(id))
    }),
);
```

`validate_using` gets a value that is not one of the options:

| Result | Effect |
|---|---|
| `Ok(())` | Accepts the value |
| `Err(Some(message))` | Refuses it with your notice |
| `Err(None)` | Refuses it with `"value" is not a valid value for Label.` |

- `apply_using` gets the query, the value and whether the token is negated, and replaces the callback for tokens.
- The values of a list match either one, and excluded values all apply.
- On other filters, a toggle filter included, both hooks do nothing, as PHP's other filter builders do not take them.

Without `apply_using`, a single value without a minus calls the callback on the query itself. A minus or several values
run as a subquery on the row key, see [Differences with PHP](differences.md#power-search).

## Tables from rows

A [table from rows](tables.md#tables-from-rows) only searches the free text, as filters are not applied there either.

## Props

The props send `searchSyntax` after `searchPlacement`, `null` without the syntax. Otherwise it holds:

| Field | Content |
|---|---|
| `keys` | Per searchable filter its `key`, `label`, `type` and `options` |
| `notices` | Per ignored token its `token` and a `message` |

`type` is `select`, `toggle`, `text`, `number` or `date`. A select or callback filter without options counts as `text`.

The translations have the `search_syntax` group for the Vue component and the notices.

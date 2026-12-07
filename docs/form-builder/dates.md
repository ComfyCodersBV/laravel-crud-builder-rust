# Date and Time

## Date and date time

```rust
Date::make("birthday")
    .label("Birthday")
    .min_date("1900-01-01")
    .max_date("2026-12-31")
    .validate_bounds(true)

DateTime::make("next_call_at")
    .label("Next call")
    .disabled_weekdays([0, 6])
```

`DateTime::make` is a date field with the time enabled.

| Option | Description |
|---|---|
| `range(bool)` | Pick a range of dates |
| `enable_time(bool)` | Pick a time too. `false` removes an earlier `enable_time(true)`, also the time of `DateTime::make` |
| `touch_picker(bool)` | Use the touch picker |
| `clearable(bool)` | Allow clearing the value |
| `minute_step`, `hours(from, to)` | The minutes and hours the time picker offers |
| `min_date`, `max_date` | The first and last date to pick |
| `min_date_from`, `max_date_from` | Take the first or last date to pick from the current value of another field |
| `validate_bounds(bool)` | Check `min_date`, `max_date`, `min_date_from` and `max_date_from` on the server too |
| `disabled_weekdays` | Weekdays that cannot be picked, `0` is Sunday |
| `disabled_dates` | Dates and periods that cannot be picked |
| `marked_dates`, `marked_dates_url` | Dates marked in the calendar, or a url that returns them |
| `week_starts_on`, `week_numbers(bool)` | The first day of the week, and week numbers |
| `format` | The display format |
| `locale` | The locale of the picker |
| `timezone` | The timezone of the value, or `Date::BROWSER_TIMEZONE` |

Options that the field does not set take the defaults of the provider, see [Configuration](configuration.md#dates).

### Min and max date from another field

```rust
DateTime::make("starts_at").label("Begint om"),

DateTime::make("ends_at")
    .label("Eindigt om")
    .min_date_from("starts_at")
```

The field sends `minDateFrom` and `maxDateFrom`, and the renderer greys out the days before (or after) the day of the
other field's current value. That day itself stays selectable. Next to a fixed `min_date` or `max_date` the stricter
bound wins, and an empty or unreadable other field falls back to the fixed bound or to no limit. The other field's
value is never changed. Inside a repeater the name points to a field in the same row. A name without text is a
definition error, as PHP throws for it. Available since crate 0.2.0, as in PHP 1.27.0.

The bound is a calendar day, not a moment: an end time before the start time on the same day is allowed. Check the
order of the two moments with your own rule, such as `after:starts_at`.

### Disabled and marked dates

`disabled_dates` takes `DisabledDate` values. `marked_dates` takes `MarkedDate` values. A text, such as
`"2026-12-25".into()`, or a `laravel::time::civil::Date` is one date. PHP takes a date object there.

```rust
Date::make("arrival")
    .disabled_dates([
        DisabledDate::from("2026-12-25"),
        DisabledDate::between("2026-07-01", "2026-07-14"),
        DisabledDate::starting("2027-01-01"),
    ])
    .marked_dates([MarkedDate::between("2026-08-01", "2026-08-07").variant("muted").label("Requested")])
```

`DisabledDate::until(to)` disables every date up to `to`. A disabled or marked date that is not a `Y-m-d` date, or not a
real day such as `2026-02-30`, is a definition error, as in PHP. A marked date or the end of a marked range is checked
on its day too, also with a time after it, since crate 0.3.1, as in PHP 1.28.1.

### Empty text instead of null

- `marked_dates_url("")` turns off the provider's url, as PHP's `markedDatesUrl(null)` does.
- `timezone("")` turns off the provider's timezone, as PHP's `timezone('')` does. PHP's `timezone(null)`, which goes
  back to the config, has no counterpart.

### Validation

- The field adds the `AvailableDate` rule for its disabled weekdays and dates.
- It adds the `DateBounds` rule for its `min_date`, `max_date`, `min_date_from` and `max_date_from` when the field or
  the provider validates bounds.
- A bound from another field reads that field from the posted input, from the same repeater row inside a repeater, and
  counts its calendar date only, so its day stays valid at any time. The stricter of it and a fixed bound wins and is
  named in the message, as in PHP 1.27.0.
- Both serialize to `available_date` and `date_bounds`, as PHP's `jsonSerialize()` does, and give the translated
  messages of the PHP package.
- `availability_rule()` and `bounds_rule(&settings)` return these rules, as PHP's `availabilityRule()` and
  `boundsRule()` do.
- A date field with a time and a timezone returns its value in the application timezone, as `Y-m-d H:i:s`.
- `DateBounds` fails a value it cannot read as a date with Laravel's `date` message, as in PHP 1.26.7. A readable value
  is a `Y-m-d` date, optionally followed by a space or `T`, an `H:i` time, seconds with a fraction and a `Z` or `+02:00`
  offset. Relative text such as `tomorrow`, and a value that is no text, fail. `null` and an empty text pass.
- The `date` rule of the field and of your own `rules` accepts a time and a zone after the date, see
  [Validation](validation.md#rules). Before crate 0.4.0 the rule only accepted `Y-m-d`.
- A zone before the time, such as `2026-12-07 UTC 14:30`, counts since crate 0.5.0, so the `date` rule, `before`, `after`
  and the other comparisons no longer read the time in the application timezone. Before it the zone was read and then
  dropped.
- A bound that starts with a `Y-m-d` date keeps working: its time counts only when it has that shape, otherwise the
  bound compares on its date.
- A bound with a time compares in the timezone of the field (or the provider's `date_timezone`), not the application
  timezone. A field in `Date::BROWSER_TIMEZONE` compares in the application timezone, as in PHP 1.26.8.

How dates are read is in [Differences with PHP](differences.md#laravel-rust-gaps).

## Time

```rust
Time::make("call_from").label("Call me from").min("08:00").max("18:00")
```

| Option | Description |
|---|---|
| `step` | The minutes between the times, a quarter hour by default |
| `min`, `max` | The first and last time to pick |
| `clearable(bool)` | Allow clearing the value |

A time field has the `date_format:H:i` rule, and the `nullable` rule unless it is required. Its clear label is
translated. Calling `min` or `max` again replaces its `after_or_equal` or `before_or_equal` rule in place, so the last
bound wins, as in PHP 1.26.7.

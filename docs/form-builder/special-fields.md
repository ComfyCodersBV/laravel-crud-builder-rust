# Money, Translatable and WYSIWYG

## Money

```rust
Money::make("hourly_rate_cents")
    .label("Hourly rate")
    .min_value(10)
    .max_value(500)
```

| Option | Description |
|---|---|
| `currency` | The currency. The provider's `money_currency` by default |
| `locale` | The locale of the amount |
| `decimals` | The number of decimals |
| `min_value`, `max_value` | The lowest and highest amount, in major units |
| `unsigned()` | No negative amounts |

- A money field sends its amounts in minor units, such as cents, with the decimals of its currency: `0` for `JPY` and
  the other zero-decimal currencies, `3` for `KWD` and the other three-decimal ones, `2` otherwise.
- A bound keeps its amount in major units and is converted to minor units when the rule and the schema are built, with
  the final currency and decimals, as in PHP 1.26.10. The order of `currency`, `decimals` and the bounds does not
  matter: `max_value(5).currency("JPY")` allows 5 yen.
- A bound between two minor units rounds inwards, after rounding to 6 decimals: up for the minimum, down for the
  maximum. `max_value(1.005)` gives 100, `currency("JPY").min_value(5.5)` gives 6 and `max_value(19.99)` gives 1999.
- A `min_value` or `max_value` that does not fit in minor units, such as `1e30`, is a definition error from `render` and
  `get_rules`.
- `locale("")` sends `"locale": ""`, as PHP's `locale('')` does. PHP's `locale(null)`, which leaves the locale out, has
  no counterpart.

Validation:

- A money field is `nullable` unless it is required, and an `integer`.
- It adds the `MoneyBounds` rule for its bounds. It serializes to `money_bounds:min,max`, as in PHP, and gives the
  translated messages of the PHP package, with the amount in major units and the currency.
- `MoneyBounds` checks every amount the `integer` rule accepts, also text with surrounding whitespace or a plus sign, a
  whole float and `true`, as PHP 1.26.10 does.
- `MoneyBounds::format(minor_units, locale)` names an amount with its currency, such as `€1,000.00` or `€ 1.000,00`.
- The field returns a whole number of minor units, or `null` for an empty value. An amount that does not fit a 64-bit
  integer makes `validate` fail with `Error::Definition`.

The crate formats amounts without PHP's `intl` extension, see [Differences with PHP](differences.md#laravel-rust-gaps).

## Translatable

A translatable field holds one value per locale:

```rust
Translatable::make("title")
    .label("Title")
    .locales(["en", "nl"])
    .locale_labels([("nl", "Nederlands")])
    .default_locale("nl")
    .field(Textarea::make("").rows(3))
    .required_locales(["nl"])
```

| Option | Description |
|---|---|
| `locales` | The locales. The provider's `translatable_locales` by default |
| `locale_labels` | `(locale, label)` pairs |
| `default_locale` | The main locale. The provider's locale when it is one of the locales, else the first |
| `field` | The field per locale, such as `Textarea::make("")` or `Money::make("")`. A text field by default |
| `required(bool)` | The field is required: its default locale, or the `required_locales` |
| `required_locales` | The locales that are required. Makes the field required |
| `stacked(bool)` | Show the locales below each other |

- `field` takes a field, where PHP also takes a class name. The name, condition and default of that field are left out,
  as in PHP.
- `required(bool)` sets the required flag of the field, as PHP's `required()` does there. It adds no `required` rule of
  its own.
- A `required` rule on the field per locale makes every locale required.

Validation:

- A translatable field is `required` or `nullable`, and an `array`.
- It adds the rules of its field under `name.locale` for every locale: `required` for the required locales and
  `nullable` for the others.
- It returns a value for each of its own locales, normalized by its field, and leaves out other locales.
- A list posted instead of a map is left out of the validated values, as Laravel does.
- Its locales are named in the messages as `Label (Locale name)`, also when labels are not attributes. A locale without
  a known name is named by its code in upper case, such as `XX` for `xx` and `XX_YY` for `xx_YY`.

## WYSIWYG

```rust
Wysiwyg::make("signature").label("Email signature").profile("email")
```

| Option | Description |
|---|---|
| `editor` | The editor. The provider's default editor by default |
| `options` | The options of the editor, as any JSON value |
| `profile` | A profile of the provider, which sets the features |

- Without `options` a field sends the provider's options of its own editor, so `editor("trix")` sends the options of
  `trix` and not those of the default editor, as PHP 1.26.11 does. An editor without options in the provider sends no
  `options`. Options set with `options()` win, before or after `editor()`.
- A profile sends its `features`, and empty options unless the field sets its own.
- An unknown profile is a definition error from `render` and `get_rules`. PHP throws it when the form is defined.
- The field returns its HTML as it is posted. The crate does not sanitise it: sanitise the HTML before you show it to
  others. The PHP package sanitises it since 1.29.0, but only when you turn it on, see
  [Differences](differences.md#validation).

Registering an editor in the browser is the same as in PHP, see the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-form-builder).

## Display

A display field shows content and sends no value:

```rust
Display::make("intro").content("Fill in the form below.")
```

- `content` takes a text or a number. `content(Value::Null)` resets it, as PHP's `content(null)` does.
- `expression` takes a JavaScript expression to show.
- A display field has no rules and is never marked required. It is left out of the defaults, the attributes and the
  validated values, and may use a reserved name, as in PHP.

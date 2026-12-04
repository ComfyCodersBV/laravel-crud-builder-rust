# Not Ported Yet

These parts of the PHP package have no counterpart in the crate yet:

- `charset` on text fields.
- Rule objects other than `AvailableDate`, `DateBounds`, `DependentOption`, `DisabledOption` and `MoneyBounds`.
- The rules that have no Laravel Rust counterpart yet, such as `regex`, `url`, `required_if`, `required_unless` and
  `size`. Using one makes `validate` fail with `Error::Definition`. See [Validation](validation.md#rules) for the rules
  that work.
- PHP's extra `validate()` arguments for messages and attributes. Use labels as attributes to name the fields, see
  [Validation](validation.md#labels-in-messages).
- `UsesForm`, `make:form-request` and the `--request` option of `make:form`, because Laravel Rust has no form requests.
  Validate in the handler instead.
- The `RecaptchaRule` object of PHP. The `recaptcha` string rule of the field does the same.
- PHP's inline custom messages and a `validation.recaptcha` line, which win over the reCAPTCHA failure reason in PHP.
- The legacy `vue-form-builder` config.

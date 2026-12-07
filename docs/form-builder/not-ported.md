# Not Ported Yet

These parts of the PHP package have no counterpart in the crate yet:

- Rule objects other than `AvailableDate`, `Charset`, `DateBounds`, `DependentOption`, `DisabledOption` and
  `MoneyBounds`.
- The rules that have no Laravel Rust counterpart yet, such as `active_url`, `exists` and `unique`. Using one makes
  `validate` fail with `Error::Definition`. See [Validation](validation.md#rules) for the rules that work.
- PHP's extra `validate()` arguments for messages and attributes. Use labels as attributes to name the fields, see
  [Validation](validation.md#labels-in-messages).
- `UsesForm`, `make:form-request` and the `--request` option of `make:form`, because Laravel Rust has no form requests.
  Validate in the handler instead: `validate(&request)` already prepares the input, checks the rules and returns the
  normalized values, which is what PHP 1.30.0 and 1.31.0 give a `FormRequest` with `UsesForm`. PHP's
  `FormConfig::prepareInput()` has no separate counterpart.
- The `RecaptchaRule` object of PHP. The `recaptcha` string rule of the field does the same.
- PHP's inline custom messages and a `validation.recaptcha` line, which win over the reCAPTCHA failure reason in PHP.
- The legacy `vue-form-builder` config.

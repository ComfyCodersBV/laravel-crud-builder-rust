# Buttons and reCAPTCHA

## Buttons

```rust
FormConfig::new()
    .field(Submit::make().label("Send message").icon("send"))
    .field(Button::named("preview").label("Preview").variant("outline").emit("preview"))
    .field(DeleteButton::make().label("Delete draft").delete_url("/contact"))
```

`Button::make()`, `Submit::make()` and `DeleteButton::make()` have no name, as PHP's `make()` without arguments.
`named("archive")` gives one. A button without a name sends `name: null` and has no rules.

The `Clickable` trait holds the options the three share:

| Option | Description |
|---|---|
| `label_html` | The label as HTML |
| `aria_label` | The label for screen readers |
| `label_expression` | A JavaScript expression for the label |
| `disabled_if` | A JavaScript expression that disables the button |
| `icon` | The icon |
| `variant` | The button style, such as `outline` |
| `confirm_title`, `confirm_message`, `cancel_label` | Ask for confirmation first |
| `delete_url` | The url a delete sends to |

`emit` exists only on `Button`: it emits an event to the page. A submit or delete button cannot emit one.

- `label_html` sends its HTML as `labelHtml`, and the text without tags as `label`, as PHP's `strip_tags()` and
  `trim()` do. A later `label` drops it again. PHP's `label()` takes an `HtmlString` there.
- A submit button is labelled `Save` and a delete button `Delete`, with the confirmation title, message and cancel
  label of the PHP package, in English or Dutch.
- A confirmation gives any button the cancel label `Cancel` unless it has one.
- An empty text or `0` leaves an option out, as PHP's `array_filter()` does.
- A submit button without an icon gets the provider's `submit_icon`. `icon("")` leaves it out, as PHP's `icon('')`
  does.
- A delete url that `SafeHref::is_safe()` refuses, such as `javascript:alert(1)`, is left out of the schema, as PHP
  1.26.6 does.
- A button that emits an event needs a name for it. A button with a delete url cannot emit one, also when that url is
  left out. Both are definition errors, as in PHP.

Handling the event on the page is the same as in PHP, see the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-form-builder).

## reCAPTCHA

The recaptcha field checks a reCAPTCHA v3 token:

```rust
Recaptcha::make().action("contact")
```

| Option | Description |
|---|---|
| `action` | The action. The provider's `recaptcha_default_action` by default |
| `min_score` | The lowest score that passes, as a float. The provider's `recaptcha_default_score` by default |
| `site_key` | The site key. The provider's site key by default |

- `Recaptcha::make()` is named `g-recaptcha-response`. `Recaptcha::named("captcha")` takes another name.
- The field sends `action` and `siteKey`.
- Its only rule is `recaptcha:action,score`. `rules` and `required` do not change it, as in PHP.
- It is never marked required unless `mark_required(true)` asks for it.

Set the keys on the provider or in the environment, see [Configuration](configuration.md#recaptcha). Put the script of
Google in the page head:

```rust
let script = FormSettings::current().await.recaptcha_script();
```

### How the token is checked

The `recaptcha` rule is implicit, as in PHP 1.26.6: it also checks a missing or `null` token.

- It posts the token with the secret key, and the client ip of the request as `remoteip`, to Google's `siteverify`
  endpoint, as PHP's `RecaptchaRule` does.
- It passes when Google answers a JSON object whose `success` is the boolean `true`, whose action matches, and whose
  `score` is a number not below the minimum. The action is not checked when the rule's action is empty or `0`. A missing
  score counts as `0`.
- A turned off reCAPTCHA passes without asking Google, also without a token.
- A missing secret key fails with "reCAPTCHA is not properly configured.".
- A token that is missing, `null`, not a text, only whitespace or longer than 4096 bytes fails without asking Google.
- An error status, an answer that is not a JSON object, a `success` such as `"true"` or `1`, a score as text, a failed
  connection and an answer that takes longer than 5 seconds fail too, with "The reCAPTCHA verification failed. Please
  try again.".
- The messages are in English or Dutch, in the locale of the provider.

### Testing

Fake the endpoint with `laravel::http::client::fake()`, as the crate's own tests do. Run the test with
`#[laravel::test]`: the rule asks Google through the HTTP client of the application. Outside an application, such as
`validate_input` in a plain `#[test]`, the rule fails the token without asking Google.

The fake is application wide in Laravel Rust: it fakes every outgoing request while its guard lives, also those of other
requests handled at the same time. Never fake Google like this in a running application.

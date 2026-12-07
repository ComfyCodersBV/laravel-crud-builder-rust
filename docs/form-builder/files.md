# File Uploads

## File and files fields

```rust
File::make("manifest")
    .label("Manifest")
    .required(true)
    .accept(["application/pdf"])

Files::make("photos")
    .label("Photos")
    .preview(true)
    .file_rules(["image", "max:2048"])
```

`Files::make` is a file field with `multiple`. The `Upload` trait holds the options both share.

| Option | Description |
|---|---|
| `accept` | The accepted types, as a list. Sets the `accept` attribute and a `mimetypes` rule |
| `preview(bool)` | Show a preview of the file |
| `multiple(bool)` | Take several files |
| `file_rules` | The rules of every uploaded file, under `name.*` |
| `current(url)`, `current_as(url, name)` | The current file of a file field |
| `current_files` | The current files of a files field |
| `removable(bool)`, `remove_flag(flag)` | Let the user remove the current file |

### Accept and file rules

- A second `accept` replaces the rule of the first.
- On a single file field, the `mimetypes` rule of `accept` stays on the field.
- On a files field, or a file field with `multiple`, it goes on every file, under `name.*` after the `file_rules`. The
  field's own `rules` in the schema leave it out, as in PHP 1.26.5.
- A rule text in `file_rules` is split on `|`, as in PHP.
- A file or files field with rules but without `required` or `nullable` gets `nullable` in front, so an optional file may
  stay empty, also in a repeater row. A field without rules keeps no rules.

### Current files

- `current(url)` names the file after the last part of the url's path, as PHP's
  `basename(parse_url($url, PHP_URL_PATH))` does. `current_as(url, name)` gives the name. PHP's `current(null)` is
  `current("")`.
- An empty url, or a url that `SafeHref::is_safe_file_url()` refuses, such as `javascript:alert(1)`, leaves the current
  file of a file field out. A files field keeps the entry with the name you gave it, without the url. That check also
  allows a `data:` url of a raster image: `png`, `jpeg`, `gif`, `webp`, `avif`, `bmp` or `x-icon`, followed by `;` or
  `,`, in any case and after the same clean-up as `SafeHref::is_safe()`. Every other `data:` url is refused, such as
  `data:image/svg+xml`, which can run a script. This holds since crate 0.3.1, as in PHP 1.28.2.
- A files field takes a list of `CurrentFile` values, each with a `key`, `name`, `size` and `url`:

```rust
Files::make("attachments")
    .current_files([
        CurrentFile::new().key("a").name("a.pdf").url("/files/a.pdf"),
        CurrentFile::new().key("b").url("/files/b.pdf"),
    ])
    .removable(true)
```

A current file without a key gets its place in the list. One without a name gets the name of its url. An unsafe url is
left out of the file, as in PHP 1.26.4.

## Validating uploads

`validate(&request)` returns the values alone. A form with file fields validates with `validate_with_files`:

```rust
pub async fn store(request: Request) -> laravel::Result<Redirect> {
    let form = ShipmentForm.validate_with_files(&request).await?;

    let reference = &form.values()["reference"];
    let manifest = form.file("manifest");
    let photos = form.files_of("photos");

    Ok(Redirect::to("/shipment"))
}
```

`ValidatedForm` holds:

| Method | Returns |
|---|---|
| `values()`, `into_values()` | The validated values, without the files |
| `files()` | Every uploaded file with its path, such as `avatar`, `attachments.0` or `barrels.1.photo` |
| `file(path)` | One uploaded file |
| `files_of(field)` | The files of a field |

PHP's `validate()` returns the files among the values. Rust values are JSON, so the files come next to them. A repeater
row that holds only files stays in the values as an empty map, so the rows keep their keys.

### File rules

- `file`, `image`, `mimes` and `mimetypes` recognize the type by the contents of the file, as Laravel does.
- `extensions` reads the name the browser sent.
- `min`, `max`, `between` and `size` measure a file in kilobytes.
- A value that is not an uploaded file fails them, also a list of files. Give a files field its rules with
  `file_rules`.

Laravel Rust recognizes the type with the `infer` crate, where PHP uses `finfo`. Binary formats such as PNG, JPEG, GIF,
WebP, PDF and ZIP are recognized alike. Text formats are not: `mimetypes:image/svg+xml` or `mimes:csv` refuses an SVG or
a CSV. Use `extensions` for those.

### Upload limits

Laravel Rust reads a multipart body once, before validation, and writes its files to temporary files. The `max` rule
runs after that, so it does not protect the server against large uploads. Set Laravel Rust's `LimitUploads` and
`LimitBody` middleware, 16 MB and 2 MB by default, or the limits of the web server in front of the app, to the largest
upload the forms accept.

- A JSON request has no files, so a file field there fails its file rules, as in PHP.
- A file posted under a name that is not a file field is ignored.
- A single file posted to a multiple file field fails with Laravel Rust's `invalid` message.

## Removing a stored file

`removable(true)` adds a remove flag, `remove_{name}` by default, or the name given to `remove_flag`. Read it after
validation:

- `removal_requested(field, &values)` tells whether the flag is on, read as Laravel's `boolean()` reads it.
- On a files field with `current_files`, the flag holds the keys to remove. `removed_keys(field, &values)` returns them,
  in the order of the files.

See [Validation](validation.md#removing-a-stored-value).

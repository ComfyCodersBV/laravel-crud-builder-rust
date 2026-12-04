# Claude instructions

## Keep the PHP package in step

This crate is the Laravel Rust port of `tranquil-tools/laravel-vue-crud-builder`, in `/var/www/packages/laravel-vue-crud-builder`. Both detect the same form fields and table columns from a database table.

- Every behaviour change here gets the same change in the PHP package, as a follow-up merge request in that repository, and the other way round.
- The parity fixtures are dumped from a released version of the PHP package, once per database driver. Bump that version when the PHP package changes, and keep the comparison at 0 differences on SQLite, MySQL and Postgres.
- A difference that cannot be avoided (a Laravel Rust gap) is documented in the README, never left silent.
- Build with `nice -n 19 env CARGO_BUILD_JOBS=2 cargo ...` and run one build at a time: Rust builds make the development machine very slow.

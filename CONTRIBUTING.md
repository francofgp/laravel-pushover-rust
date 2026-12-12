# Contributing

Please open an issue before a substantial change. Include tests for observable behavior and update the README when
the public API changes.

This package is a port: the PHP package's methods, parameters and messages define its contract. A deliberate
difference goes to the README's "Differences from the PHP package" and to `parity.toml` as `diverged`, and a new
ability of the PHP package gets an `[[ability]]` in `parity.toml` with the test that covers it.

Before a pull request, run:

```shell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

CI also runs the tests on Windows and macOS and with Rust 1.99, builds the docs, runs `cargo deny check`, and runs
`compat/run.sh`, which regenerates `compat/fixtures` with the PHP package and fails if they changed. To add a case,
add it to `compat/cases.json` and run `compat/run.sh` with PHP 8.3+ (with the `exif` extension) and Composer; the
Rust side replays every fixture in `tests/compat.rs`. A nightly workflow checks the dependencies for advisories and
runs the tests against Laravel for Rust's development branch (`0.x`). Read [AGENTS.md](AGENTS.md) for the package's
conventions.

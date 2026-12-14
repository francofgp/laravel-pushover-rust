# AGENTS.md · laravel-pushover (Rust)

Port of `laravel-notification-channels/pushover` (PHP) to Laravel for Rust (`laravel-rust` on crates.io). See `README.md`.
PHP original, for reference: `../pushover-php` (tag 6.0.0; its `tests/` describe what the package does). Research, plan
and evidence: `../Workbench/projects/laravel-rust/2026-12-primer-port/`.

## Commands

- `cargo fmt --check` · `cargo clippy --locked --all-targets -- -D warnings` · `cargo test --locked` before committing.
  CI runs them on Linux, Windows and macOS with stable and the MSRV (1.99), plus `cargo doc` with `-D warnings`,
  `cargo publish --dry-run`, `cargo deny check` and the PHP fixtures check (`compat/run.sh`, needs PHP 8.3+ with `exif`, and Composer).
  `.github/workflows/nightly.yml` tests against laravel-rust's 0.x branch every night.
- Actions are pinned by commit SHA with the version in a comment; Dependabot updates them and `laravel-rust`.
- New dependencies: exact need only, a version published at least 7 days ago (security fixes excepted), and
  `cargo deny check` green.

## Structure

- `src/channel.rs`: `Pushover`, the `#[notification::channel(name = "pushover")]` (PHP's `PushoverChannel`). Its
  `send` mirrors PHP's `PushoverChannel::send`.
- `src/client.rs`: `Client`, the API client (PHP's `Pushover`). `src/image.rs`: the image attachment.
- `src/message.rs`, `src/receiver.rs`: `PushoverMessage` (with the `Priority` and `Format` enums) and
  `PushoverReceiver`. Method names follow PHP's in snake_case, except where Laravel for Rust has its own convention
  (`new`, `user_key`, `token`). The JSON a queued notification stores must keep 0.1's shape (`Stored`).
- `src/error.rs`: `CouldNotSendNotification` and `PushoverError`. `src/event.rs`: `PushoverNotificationFailed`.
- `src/config.rs`: `PushoverConfig` (`PUSHOVER_TOKEN`) and `PushoverServiceProvider`.
- `tests/`: one file per PHP test class plus `queue.rs`; `tests/common` builds the test application.
- `compat/`: the PHP generator of `compat/fixtures/*.json` and `run.sh`. Don't edit the fixtures by hand: regenerate them.

## Rules

- Parity with the PHP package is the point: same parameters, values, order and messages. A deliberate difference goes
  to the README ("Differences from PHP") and to `parity.toml` as `diverged`.
- New behavior of a PHP ability gets a test, and its `[[ability]]` in `parity.toml` lists that test.
- Keep `laravel-rust` on its latest release: the package-port directory ranks ports two framework releases behind lower.
- Releases are consecutive patch tags (`v0.1.1`, `v0.1.2`, ...) with a `CHANGELOG.md` entry, `cargo publish` and a GitHub
  release. Never move or delete a published tag. Pushing, tagging and publishing only when the maintainer asks.

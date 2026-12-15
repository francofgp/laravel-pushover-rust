<div align="center">

# Pushover for Laravel for Rust

**Send [Pushover](https://pushover.net) notifications from [Laravel for Rust](https://github.com/laravel/rust-framework).**<br>
A direct port of [`laravel-notification-channels/pushover`](https://github.com/laravel-notification-channels/pushover) 6.0.0.

[![CI](https://img.shields.io/github/actions/workflow/status/francofgp/laravel-pushover-rust/ci.yml?branch=main&label=CI&logo=githubactions&logoColor=white)](https://github.com/francofgp/laravel-pushover-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-pushover?logo=rust)](https://crates.io/crates/laravel-pushover)
[![docs.rs](https://img.shields.io/docsrs/laravel-pushover?logo=docsdotrs)](https://docs.rs/laravel-pushover)
[![Downloads](https://img.shields.io/crates/d/laravel-pushover)](https://crates.io/crates/laravel-pushover)
[![Laravel for Rust 0.3](https://img.shields.io/badge/Laravel%20for%20Rust-0.3-FF2D20?logo=laravel&logoColor=white)](https://github.com/laravel/rust-framework)
[![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?logo=rust)](#compatibility)
<br>
[![PHP parity](https://img.shields.io/badge/PHP%20parity-30%20abilities%20%C2%B7%2021%20fixtures-777BB4?logo=php&logoColor=white)](parity.toml)
[![Package port directory](https://img.shields.io/badge/package--port-ported-2ea44f)](https://package-port.laravel.cloud)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/francofgp/laravel-pushover-rust/badge)](https://scorecard.dev/viewer/?uri=github.com/francofgp/laravel-pushover-rust)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE.md)

</div>

---

```rust
#[notification]
impl InvoicePaid {
    #[via(Pushover)]
    fn pushover(&self, _user: &User) -> PushoverMessage {
        PushoverMessage::new("The invoice has been paid.")
            .title("Invoice paid")
            .high_priority()
            .url("https://example.com/invoices", "Go to your invoices")
    }
}
```

## Why this crate

- **Same behavior as the PHP package.** The same parameters, in the same order and with the same values, and the same
  error messages. CI regenerates 21 [fixtures](compat/cases.json) with the PHP package and checks the port against
  them; [`parity.toml`](parity.toml) lists every ability of the PHP package with the test that covers it.
- **Feels like Laravel for Rust.** A `#[notification::channel]`, `Receives<Pushover>`, a config section read from
  the environment and a service provider, like the framework's own channels.
- **Every Pushover feature.** HTML and monospace text, titles, URLs, sounds, priorities with emergency retries,
  callbacks, time to live, devices, group keys, per-user application tokens and image attachments.
- **Safe on the queue.** Queued notifications retry server errors and give up on refusals; an emergency message
  can't be built without its retry and expiry times.
- **Tested on real devices.** Sent to Android from the PHP package and from this crate, side by side.

## Contents

- [Installation](#installation)
- [Usage](#usage) · [Receivers](#receivers) · [Message methods](#message-methods) · [Priorities](#priorities) · [Images](#images)
- [Errors and failures](#errors-and-failures) · [Testing](#testing) · [The API client](#the-api-client)
- [Moving from PHP](#moving-from-php) · [Differences from the PHP package](#differences-from-the-php-package)
- [Compatibility](#compatibility) · [Contributing](#contributing) · [Credits](#credits)

## Installation

```shell
cargo add laravel-pushover
```

Register the service provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_pushover::PushoverServiceProvider);
    })
```

[Register an application](https://pushover.net/apps/build) on Pushover and put its API token in `.env`:

```ini
PUSHOVER_TOKEN=azGDORePK8gMaC0QOYAMyEEuzJnyUi
```

## Usage

**1. Build the message** in a `#[via(Pushover)]` method of your notification:

```rust
use laravel::notification;
use laravel_pushover::{Pushover, PushoverMessage};

pub struct InvoicePaid;

#[notification]
impl InvoicePaid {
    #[via(Pushover)]
    fn pushover(&self, _user: &User) -> PushoverMessage {
        PushoverMessage::new("The invoice has been paid.")
            .title("Invoice paid")
            .sound("incoming")
            .low_priority()
            .url("http://example.com/invoices", "Go to your invoices")
    }
}
```

**2. Tell Laravel where the notifiable receives it.** Usually a `User` with a `pushover_key` column:

```rust
use laravel::notification::Receives;
use laravel_pushover::{Pushover, PushoverReceiver};

impl Receives<Pushover> for User {
    fn route(&self) -> Option<PushoverReceiver> {
        self.pushover_key.as_ref().map(Into::into)
    }
}
```

A key given this way must be 30 characters long, as Pushover's keys are. `None`, an empty key or `"0"` skips
Pushover for that user.

**3. Send or queue it:**

```rust
notification::to(&user).queue(InvoicePaid).await?;
```

### Receivers

```rust
// Specific devices
PushoverReceiver::user_key("pushover-key").to_device("iphone").to_device("desktop");
PushoverReceiver::user_key("pushover-key").to_device(["iphone", "desktop"]);

// The user's own application token instead of PUSHOVER_TOKEN
PushoverReceiver::user_key("pushover-key").token("app-token");

// A delivery group
PushoverReceiver::group_key("pushover-group-key");
```

### Message methods

| Method | Description |
| --- | --- |
| `new(message)`, `content(message)` | The message text. |
| `html()` · `monospace()` · `plain()` | Send the text as [HTML](https://pushover.net/api#html), in a monospace font, or as plain text (the default). |
| `title(title)` | The message title. |
| `time(timestamp)` | A Unix timestamp (`i64`) or a `laravel::time::Timestamp`. |
| `url(url, title)` | A [supplementary URL](https://pushover.net/api#urls) and its title, which may be `""`. |
| `sound(sound)` | The [notification sound](https://pushover.net/api#sounds). |
| `image(image)` | A path or URL of an image to attach. See [Images](#images). |
| `priority(priority)` | A [`Priority`](#priorities). |
| `lowest_priority()` · `low_priority()` · `normal_priority()` · `high_priority()` | Shortcuts for the priorities. |
| `emergency_priority(retry, expire)` | Repeat every `retry` seconds until acknowledged or `expire` seconds pass. |
| `callback(url)` | A public URL Pushover calls when the user acknowledges an emergency message. |
| `ttl(seconds)` | The [time to live](https://pushover.net/api#ttl). Pushover ignores it for emergency messages. |

### Priorities

```rust
use laravel_pushover::Priority;

message.priority(Priority::High);
message.priority(Priority::Emergency { retry: 60, expire: 3600 });

// PHP's numbers, -2 to 2
let priority = Priority::from_value(2, Some(60), Some(3600))?;
```

An emergency message can't exist without its retry and expiry times: `Priority::Emergency` holds them.

### Images

`image()` takes a path, read from the application's base path when it's relative, or an `http`/`https` URL. When
the image can't be read, is larger than 2.5 MB or isn't an image, the message is sent without it, as in PHP. A URL
is downloaded by your server, so only pass URLs you trust: the download stops at 2.5 MB or after 30 seconds.

### Errors and failures

| What happens | Result |
| --- | --- |
| Pushover answers 4xx or 5xx | The send fails with `CouldNotSendNotification`, listing Pushover's `errors`. A queued notification gives up on a 4xx (other than 408, 409 and 429) and retries a 5xx. |
| Pushover can't be reached | The channel dispatches `PushoverNotificationFailed` instead of failing, as PHP dispatches `NotificationFailed`. |
| No `PUSHOVER_TOKEN` and no receiver token | The send fails with `PushoverError::MissingApplicationToken` before calling Pushover. |
| A plain key that isn't 30 characters long | The send fails with `CouldNotSendNotification` before calling Pushover. |

```rust
use laravel::event::{Event, listener};
use laravel_pushover::PushoverNotificationFailed;

#[listener]
async fn pushover_failed(event: Event<PushoverNotificationFailed>) {
    tracing::warn!(user = event.receiver.key(), "{}", event.error);
}
```

<details>
<summary>More about failures</summary>

- As in PHP, if a failure listener fails, the send fails with the listener's error, and a queued notification is
  retried.
- The event isn't `Queueable`: a queued listener's payload isn't encrypted, and the receiver can hold an application
  token. A listener that needs the queue can dispatch a job of its own.
- A key of the wrong length and a missing token fail every attempt, but a queued notification still retries them:
  Laravel for Rust 0.3 gives packages no way to mark an error as final.

</details>

### Testing

`notification::fake()` records the message instead of sending it:

```rust
let notifications = notification::fake();

// ...

notifications.assert_sent_to_where::<InvoicePaid>(&user, |sent| {
    sent.message::<Pushover>()
        .is_some_and(|message| message.title.as_deref() == Some("Invoice paid"))
});
```

### The API client

`Client` is what the channel uses (PHP's `Pushover`). Call it to send parameters of your own:

```rust
use laravel_pushover::Client;

Client::new(token)
    .send([
        ("user", Some(user_key)),
        ("message", Some("Backup finished".to_owned())),
    ])
    .await?;
```

## Moving from PHP

| PHP | Rust |
| --- | --- |
| `'pushover' => ['token' => env('…')]` in `config/services.php` | `PUSHOVER_TOKEN`, read by `PushoverServiceProvider` |
| `via()` returns `[PushoverChannel::class]` | `#[via(Pushover)]` on the method that builds the message |
| `toPushover($notifiable)` | that method |
| `routeNotificationForPushover()` returns a key or a `PushoverReceiver` | `Receives<Pushover>::route` returns `Option<PushoverReceiver>` (a key converts with `.into()`) |
| `PushoverMessage::create('…')->lowPriority()` | `PushoverMessage::new("…").low_priority()` |
| `->priority(PushoverMessage::EMERGENCY_PRIORITY, 60, 600)` | `.emergency_priority(60, 600)` or `.priority(Priority::Emergency { retry: 60, expire: 600 })` |
| `PushoverReceiver::withUserKey('…')->withApplicationToken('…')` | `PushoverReceiver::user_key("…").token("…")` |
| `Pushover` (the API client) | `Client` |
| `NotificationFailed` listener | `PushoverNotificationFailed` listener |

## Differences from the PHP package

<details>
<summary>Every deliberate difference, also listed in <code>parity.toml</code> as <code>diverged</code></summary>

- **Failure event.** Laravel for Rust has no `NotificationFailed` event, so the channel dispatches its own
  `PushoverNotificationFailed`, with the receiver, the message and the error text.
- **Errors don't name the notifiable.** A Laravel for Rust channel receives the route and the message, not the
  notifiable, so `… for notifiable 'App\Models\User' with id '1': …` reads `Pushover responded with an error (400): …`.
  There are no on-demand (anonymous) notifiables in Laravel for Rust.
- **Encoding.** Same parameters, order and values, including the empty ones. PHP always sends `multipart/form-data`;
  the port sends them URL-encoded unless there's an image, because Laravel's HTTP client only builds a multipart body
  around a file. Pushover accepts both.
- **Priorities and formats.** Enums (`Priority`, `Format`) instead of integer constants. PHP throws
  `EmergencyNotificationRequiresRetryAndExpire` from `priority()`; `Priority::from_value` returns
  `PushoverError::EmergencyRequiresRetryAndExpire` with the same message, also for numbers outside -2 to 2.
- **Errors.** `CouldNotSendNotification` keeps its PHP name; `ServiceCommunicationError` is
  `PushoverError::ServiceCommunication`, with the same message.
- **Names.** The channel is `Pushover` (PHP's `PushoverChannel`) and the client is `Client` (PHP's `Pushover`), as
  Laravel for Rust names channels after the service. `new` instead of `create`, and `user_key`, `group_key` and
  `token` instead of `withUserKey`, `withGroupKey` and `withApplicationToken`.
- **Token.** PHP reads `services.pushover.token` and fails with a `TypeError` when it's missing, even if the receiver
  has a token. The port reads `PUSHOVER_TOKEN`, accepts a receiver's token alone, and fails with
  `PushoverError::MissingApplicationToken` when there's neither.
- **Images.** PHP reads a relative path from the working directory and uses `exif_imagetype`; the port reads it from
  the application's base path and detects the same types from the file's first bytes, except WBMP and XBM. PHP
  downloads a URL three times; the port downloads it once, streamed and abandoned past 2.5 MB. Only `http` and
  `https` URLs work: PHP's `file_get_contents` also reads `file:`, `data:` and `ftp:` URLs.
- **No facade or published config.** The configuration comes from the environment; an application can change it in
  `with_config` (`config.section_mut::<PushoverConfig>()`).

</details>

## Compatibility

| laravel-pushover | Laravel for Rust | Rust | PHP package |
| --- | --- | --- | --- |
| 0.2, 0.1 | 0.3 | 1.99 or later | 6.0.0 |

The crate follows Laravel for Rust's releases: a nightly job tests it against the framework's development branch.
See the [changelog](CHANGELOG.md) for what changed, including the [0.1 → 0.2 migration](CHANGELOG.md#v020).

## Contributing

Pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks to run and how the PHP fixtures
work. Report vulnerabilities privately, as [SECURITY.md](SECURITY.md) explains.

## Credits

- [Casper Boone](https://github.com/casperboone), [Kevin Woblick](https://github.com/kovah) and the
  [contributors](https://github.com/laravel-notification-channels/pushover/graphs/contributors) of the PHP package
- [Franco Giuliano Pértile](https://github.com/francofgp), the Rust port

This is a community port, not affiliated with the Laravel Notification Channels organization.

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).

# Pushover Notifications for Laravel for Rust

[![CI](https://github.com/francofgp/laravel-pushover-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/francofgp/laravel-pushover-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-pushover.svg)](https://crates.io/crates/laravel-pushover)
[![docs.rs](https://img.shields.io/docsrs/laravel-pushover)](https://docs.rs/laravel-pushover)

Send [Pushover](https://pushover.net) notifications from [Laravel for Rust](https://github.com/laravel/rust-framework).

This is a port of [`laravel-notification-channels/pushover`](https://github.com/laravel-notification-channels/pushover)
6.0.0 to Laravel for Rust: the same channel, message builder and receiver, sending the same parameters to Pushover
with the same errors. Every case in [`compat/cases.json`](compat/cases.json) runs through the PHP package and the
port, and CI checks that both send the same request. [`parity.toml`](parity.toml) lists every feature of the PHP
package with the test that covers it.

It's a community port, not affiliated with the laravel-notification-channels organization.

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

| Package | Laravel for Rust | Rust |
| --- | --- | --- |
| 0.2, 0.1 | 0.3 | 1.99 or later |

### Setting up your Pushover account

To send notifications via Pushover, you need to [register an application](https://pushover.net/apps/build). Put its
API token in your `.env` file:

```ini
PUSHOVER_TOKEN=azGDORePK8gMaC0QOYAMyEEuzJnyUi
```

## Usage

Build the message in a `#[via(Pushover)]` method of your notification:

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

Tell Laravel where your notifiable receives Pushover messages by implementing `Receives<Pushover>`. Usually
this is the `User` model, with a `pushover_key` column the user can edit:

```rust
use laravel::notification::Receives;
use laravel_pushover::{Pushover, PushoverReceiver};

impl Receives<Pushover> for User {
    fn route(&self) -> Option<PushoverReceiver> {
        self.pushover_key.as_ref().map(Into::into)
    }
}
```

A key given this way must be 30 characters long, as Pushover's user and group keys are. When `route` returns `None`
or an empty key, the notification skips Pushover for that user.

Then send or queue the notification as usual:

```rust
notification::to(&user).queue(InvoicePaid).await?;
```

### Advanced usage and configuration

To send to specific devices, return a `PushoverReceiver`:

```rust
fn route(&self) -> Option<PushoverReceiver> {
    Some(
        PushoverReceiver::user_key("pushover-key")
            .to_device("iphone")
            .to_device("desktop"),
        // or: .to_device(["iphone", "desktop"])
    )
}
```

To replace the configured application token, for example because each user has their own:

```rust
fn route(&self) -> Option<PushoverReceiver> {
    Some(PushoverReceiver::user_key("pushover-key").token("app-token"))
}
```

To send to a Pushover group:

```rust
fn route(&self) -> Option<PushoverReceiver> {
    Some(PushoverReceiver::group_key("pushover-group-key"))
}
```

### Available message methods

| Method | Description |
| --- | --- |
| `content(message)` | The message text, which `new(message)` sets too. |
| `html()` | Sends the message as [HTML](https://pushover.net/api#html). |
| `monospace()` | Sends the message in a monospace font. |
| `plain()` | Sends the message as plain text, the default. |
| `title(title)` | The message title. |
| `time(timestamp)` | A Unix timestamp (`i64`) or a `laravel::time::Timestamp`. |
| `url(url, title)` | A [supplementary URL](https://pushover.net/api#urls) and its title, which may be `""`. |
| `sound(sound)` | The [notification sound](https://pushover.net/api#sounds). |
| `image(image)` | A path or URL of an image to attach. A relative path is read from the application's base path. If the image can't be read, is larger than 2.5 MB or isn't an image, the message is sent without it. A URL is downloaded by your server, as in PHP, so only pass URLs you trust; the download stops at 2.5 MB or after 30 seconds. |
| `priority(priority)` | A `Priority`: `Lowest`, `Low`, `Normal`, `High` or `Emergency { retry, expire }`, with the retry and expiry times in seconds. `Priority::from_value(-2..=2, retry, expire)` takes PHP's numbers. |
| `lowest_priority()` | Set the priority to the lowest. |
| `low_priority()` | Set the priority to low. |
| `normal_priority()` | Set the priority to normal. |
| `high_priority()` | Set the priority to high. |
| `emergency_priority(retry, expire)` | Set the priority to emergency, with the retry and expiry times in seconds. |
| `callback(url)` | A public URL that Pushover calls when the user acknowledges an emergency message. |
| `ttl(seconds)` | The [time to live](https://pushover.net/api#ttl), after which the message is deleted from the devices it reached. Pushover ignores it for emergency messages. |

An emergency message can't be built without its retry and expiry times: `Priority::Emergency` holds them.

### Errors and failures

- When Pushover answers with an error, the send fails with `CouldNotSendNotification`, whose message lists
  Pushover's `errors`. A queued notification isn't retried after a 4xx answer (other than 408, 409 and 429),
  because sending it again can't succeed; after a 5xx answer the queue retries it.
- When the request gets no answer, such as when Pushover can't be reached, the channel dispatches a
  `PushoverNotificationFailed` event instead of failing, as the PHP package dispatches `NotificationFailed`:

  ```rust
  use laravel::event::{Event, listener};
  use laravel_pushover::PushoverNotificationFailed;

  #[listener]
  async fn pushover_failed(event: Event<PushoverNotificationFailed>) {
      tracing::warn!(user = event.receiver.key(), "{}", event.error);
  }
  ```

  As in PHP, if a listener fails, the send fails with the listener's error, and a queued notification is
  retried. The event isn't `Queueable`, so its listeners run when it's dispatched: a queued listener's payload isn't
  encrypted, and the receiver can hold an application token. A listener that needs the queue can dispatch a job
  of its own with what it needs from the event.
- Without `PUSHOVER_TOKEN` and without a token on the receiver, the send fails with `PushoverError::MissingApplicationToken`
  before calling Pushover.
- A key of the wrong length and a missing token fail every attempt, but a queued notification still retries them
  like any other error: Laravel for Rust 0.3 gives packages no way to mark an error as final.

### Sending without a notification

`Client` is the API client the channel uses (PHP's `Pushover`). Call it to send parameters of your own:

```rust
use laravel_pushover::Client;

Client::new(token)
    .send([
        ("user", Some(user_key)),
        ("message", Some("Backup finished".to_owned())),
    ])
    .await?;
```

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

## Moving from PHP

| PHP | Rust |
| --- | --- |
| `'pushover' => ['token' => env('…')]` in `config/services.php`, with an environment variable of your choice | `PUSHOVER_TOKEN`, read by `PushoverServiceProvider` |
| `via()` returns `[PushoverChannel::class]` | `#[via(Pushover)]` on the method that builds the message |
| `toPushover($notifiable)` | that method |
| `routeNotificationForPushover()` returns a key or a `PushoverReceiver` | `Receives<Pushover>::route` returns `Option<PushoverReceiver>` (a key converts with `.into()`) |
| `PushoverMessage::create('…')->lowPriority()` | `PushoverMessage::new("…").low_priority()` |
| `->priority(PushoverMessage::EMERGENCY_PRIORITY, 60, 600)` | `.priority(Priority::Emergency { retry: 60, expire: 600 })` or `.emergency_priority(60, 600)` |
| `PushoverReceiver::withUserKey('…')->withApplicationToken('…')` | `PushoverReceiver::user_key("…").token("…")` |
| `Pushover` (the API client) | `Client` |
| `NotificationFailed` listener | `PushoverNotificationFailed` listener |

## Differences from the PHP package

- **Failure event.** Laravel for Rust has no `NotificationFailed` event, so the channel dispatches its own
  `PushoverNotificationFailed`, with the receiver, the message and the error text instead of the notifiable and the
  notification.
- **Errors don't name the notifiable.** A Laravel for Rust channel receives the route and the message, not the
  notifiable, so `Pushover responded with an error (400) for notifiable 'App\Models\User' with id '1': …` reads
  `Pushover responded with an error (400): …`, and a key of the wrong length always gets the message PHP gives an
  anonymous notifiable. There are no on-demand (anonymous) notifiables in Laravel for Rust.
- **Encoding.** The parameters, their order and their values are the PHP package's, including the empty ones. PHP
  always sends them as `multipart/form-data`; the port sends them URL-encoded unless there's an image, because
  Laravel's HTTP client only builds a multipart body around a file. Pushover accepts both.
- **Priorities.** PHP takes any number and throws `EmergencyNotificationRequiresRetryAndExpire` from `priority()`
  for an emergency without its times. The port's `Priority` enum can't hold that, and `Priority::from_value`
  returns `PushoverError::EmergencyRequiresRetryAndExpire`, with PHP's message, for it and for numbers outside -2 to 2.
- **Errors.** `CouldNotSendNotification` keeps its PHP name. `ServiceCommunicationError` is
  `PushoverError::ServiceCommunication`, with the same message.
- **Names.** The channel is `Pushover` (PHP's `PushoverChannel`) and the API client is `Client` (PHP's `Pushover`),
  as Laravel for Rust names channels after the service. Methods follow Rust's conventions: `new` instead of `create`,
  and `user_key`, `group_key` and `token` instead of `withUserKey`, `withGroupKey` and `withApplicationToken`.
- **Token.** PHP reads `services.pushover.token` and fails with a `TypeError` when it's missing, even if the
  receiver has a token. The port reads `PUSHOVER_TOKEN`, accepts a receiver's token alone, and fails with
  `PushoverError::MissingApplicationToken` when there's neither.
- **Images.** PHP reads a relative path from the working directory and detects the type with `exif_imagetype`. The
  port reads it from the application's base path and detects the same types from the file's first bytes, except
  WBMP and XBM, which have no signature. PHP downloads an image URL three times (size, type, contents); the port
  downloads it once, streamed and abandoned once it passes 2.5 MB. Only `http` and `https` URLs work: PHP's
  `file_get_contents` also reads `file:`, `data:` and `ftp:` URLs.
- **No facade or published config.** The configuration comes from the environment, and an application can change
  it in `with_config` (`config.section_mut::<PushoverConfig>()`).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

See [SECURITY.md](SECURITY.md).

## Credits

- [Casper Boone](https://github.com/casperboone), [Kevin Woblick](https://github.com/kovah) and the
  [contributors](https://github.com/laravel-notification-channels/pushover/graphs/contributors) of the PHP package
- [Franco Giuliano Pértile](https://github.com/francofgp), the Rust port

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).

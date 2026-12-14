//! Pushover notifications for [Laravel for Rust](https://github.com/laravel/rust-framework): a port
//! of [`laravel-notification-channels/pushover`](https://github.com/laravel-notification-channels/pushover).
//!
//! Register [`PushoverServiceProvider`], set `PUSHOVER_TOKEN`, give your notifiable a
//! [`PushoverReceiver`] with `Receives<Pushover>`, and build a [`PushoverMessage`] in a
//! `#[via(Pushover)]` method of your notification. The README covers each piece and how
//! the port differs from the PHP package.

mod channel;
mod client;
mod config;
mod error;
mod event;
mod image;
mod message;
mod receiver;

pub use channel::Pushover;
pub use client::{API_URL, Client, IMAGE_SIZE_LIMIT};
pub use config::{PushoverConfig, PushoverServiceProvider};
pub use error::{CouldNotSendNotification, PushoverError};
pub use event::PushoverNotificationFailed;
pub use message::{Format, IntoUnixTime, Priority, PushoverMessage};
pub use receiver::{Devices, IntoDevices, PushoverReceiver};

/// The channel's name before 0.2.0.
#[deprecated(
    since = "0.2.0",
    note = "the channel is now `Pushover`, and the API client is `Client`"
)]
pub type PushoverChannel = Pushover;

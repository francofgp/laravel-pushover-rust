//! Pushover notifications for [Laravel for Rust](https://github.com/laravel/rust-framework): a port
//! of [`laravel-notification-channels/pushover`](https://github.com/laravel-notification-channels/pushover).
//!
//! Register [`PushoverServiceProvider`], set `PUSHOVER_TOKEN`, give your notifiable a
//! [`PushoverReceiver`] with `Receives<PushoverChannel>`, and build a [`PushoverMessage`] in a
//! `#[via(PushoverChannel)]` method of your notification. The README covers each piece and how
//! the port differs from the PHP package.

mod channel;
mod config;
mod error;
mod event;
mod image;
mod message;
mod pushover;
mod receiver;

pub use channel::PushoverChannel;
pub use config::{PushoverConfig, PushoverServiceProvider};
pub use error::{
    CouldNotSendNotification, EmergencyNotificationRequiresRetryAndExpire, MissingApplicationToken,
    ServiceCommunicationError,
};
pub use event::PushoverNotificationFailed;
pub use message::{IntoUnixTime, PushoverMessage};
pub use pushover::{API_URL, IMAGE_SIZE_LIMIT, Pushover};
pub use receiver::{Devices, IntoDevices, PushoverReceiver};

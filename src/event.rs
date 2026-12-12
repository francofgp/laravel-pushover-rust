use laravel::event::Event;

use crate::{PushoverMessage, PushoverReceiver};

/// The request to Pushover failed without an answer, such as when the host couldn't be reached.
///
/// The channel dispatches it instead of failing the send, as the PHP package dispatches
/// Laravel's `NotificationFailed`, which Laravel for Rust doesn't have:
///
/// ```
/// use laravel::event::{Event, listener};
/// use laravel_pushover::PushoverNotificationFailed;
///
/// #[listener]
/// async fn pushover_failed(event: Event<PushoverNotificationFailed>) {
///     eprintln!("Pushover message for {} failed: {}", event.receiver.key(), event.error);
/// }
/// ```
#[derive(Debug, Clone, Event)]
pub struct PushoverNotificationFailed {
    /// Who the message was for.
    pub receiver: PushoverReceiver,
    /// The message that wasn't sent.
    pub message: PushoverMessage,
    /// What went wrong, as the PHP package words it.
    pub error: String,
}

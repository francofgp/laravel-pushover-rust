use laravel::notification;

use crate::config::PushoverConfig;
use crate::error::{CouldNotSendNotification, PushoverError};
use crate::{Client, PushoverMessage, PushoverNotificationFailed, PushoverReceiver};

/// The Pushover notification channel: the PHP package's `PushoverChannel`.
///
/// A notification builds its message in a `#[via(Pushover)]` method, and the notifiable
/// says where it goes with `Receives<Pushover>`:
///
/// ```
/// use laravel::notification;
/// use laravel::notification::Receives;
/// use laravel_pushover::{Pushover, PushoverMessage, PushoverReceiver};
///
/// pub struct User {
///     pub pushover_key: Option<String>,
/// }
///
/// impl Receives<Pushover> for User {
///     fn route(&self) -> Option<PushoverReceiver> {
///         self.pushover_key.as_ref().map(Into::into)
///     }
/// }
///
/// pub struct InvoicePaid;
///
/// #[notification]
/// impl InvoicePaid {
///     #[via(Pushover)]
///     fn pushover(&self, _user: &User) -> PushoverMessage {
///         PushoverMessage::new("The invoice has been paid.").title("Invoice paid")
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Pushover;

#[notification::channel(name = "pushover")]
impl Pushover {
    async fn send(receiver: PushoverReceiver, message: PushoverMessage) -> laravel::Result<()> {
        deliver(receiver, message).await
    }
}

/// Send the message as the PHP package's `Pushover::send` does.
async fn deliver(receiver: PushoverReceiver, message: PushoverMessage) -> laravel::Result<()> {
    if receiver.is_plain_key() {
        // PHP skips a falsy route: an empty string or "0".
        if receiver.key().is_empty() || receiver.key() == "0" {
            return Ok(());
        }

        if receiver.key().len() != 30 {
            return Err(CouldNotSendNotification::pushover_key_has_wrong_length().into());
        }
    }

    let token = laravel::config()
        .get::<PushoverConfig>()
        .and_then(|config| config.token.clone())
        .filter(|token| !token.is_empty());

    if token.is_none() && receiver.application_token().is_none() {
        return Err(PushoverError::MissingApplicationToken.into());
    }

    let params = message
        .to_array()
        .into_iter()
        .chain(receiver.to_array().into_iter().map(|(name, value)| (name, Some(value))));

    match Client::new(token.unwrap_or_default()).send(params).await {
        Ok(_) => Ok(()),
        Err(error) if matches!(error.downcast_ref(), Some(PushoverError::ServiceCommunication(_))) => {
            PushoverNotificationFailed {
                receiver,
                message,
                error: error.to_string(),
            }
            .dispatch()
            .await
        }
        Err(error) => Err(error),
    }
}

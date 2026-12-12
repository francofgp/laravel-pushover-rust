use std::error::Error as StdError;
use std::fmt;

use laravel::http::client;

/// Pushover refused the message, or the receiver's key can't be valid.
///
/// When Pushover answered, the error's source is the HTTP client's error with the response, so a
/// queued notification isn't retried after a 4xx response other than 408, 409 or 429.
#[derive(Debug)]
pub struct CouldNotSendNotification {
    message: String,
    status: Option<u16>,
    response: Option<client::Error>,
}

impl CouldNotSendNotification {
    /// Pushover answered with an error status. The message lists Pushover's `errors`, when the
    /// body has them.
    pub fn service_responded_with_an_error(response: client::Response) -> Self {
        let status = response.status().as_u16();
        let mut message = format!("Pushover responded with an error ({status})");

        let errors = response
            .json::<serde_json::Value>()
            .ok()
            .and_then(|body| body.get("errors").and_then(serde_json::Value::as_array).cloned());

        if let Some(errors) = errors {
            let errors: Vec<String> = errors
                .iter()
                .map(|error| error.as_str().map_or_else(|| error.to_string(), str::to_owned))
                .collect();
            message = format!("{message}: {}", errors.join(", "));
        }

        Self {
            message,
            status: Some(status),
            response: Some(client::Error::Status(Box::new(response))),
        }
    }

    /// A key given as a plain string isn't 30 characters long.
    pub fn pushover_key_has_wrong_length() -> Self {
        Self {
            message: "Pushover key has wrong length. It needs to be 30 characters long.".to_owned(),
            status: None,
            response: None,
        }
    }

    /// The HTTP status Pushover answered with, if it answered.
    pub fn status(&self) -> Option<u16> {
        self.status
    }

    /// Pushover's response, if it answered.
    pub fn response(&self) -> Option<&client::Response> {
        self.response.as_ref().and_then(client::Error::response)
    }
}

impl fmt::Display for CouldNotSendNotification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl StdError for CouldNotSendNotification {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.response.as_ref().map(|error| error as &(dyn StdError + 'static))
    }
}

/// The request to Pushover failed without a response, such as when the host can't be reached.
///
/// The channel reports it with a [`PushoverNotificationFailed`](crate::PushoverNotificationFailed)
/// event instead of failing the send, as the PHP package does.
#[derive(Debug)]
pub struct ServiceCommunicationError {
    message: String,
    source: Option<client::Error>,
}

impl ServiceCommunicationError {
    /// The request failed with this error.
    pub fn communication_failed(error: client::Error) -> Self {
        Self {
            message: format!("The communication with Pushover failed because `0 - {error}`"),
            source: Some(error),
        }
    }
}

impl fmt::Display for ServiceCommunicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl StdError for ServiceCommunicationError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_ref().map(|error| error as &(dyn StdError + 'static))
    }
}

/// An emergency message needs a retry and an expiry time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmergencyNotificationRequiresRetryAndExpire;

impl fmt::Display for EmergencyNotificationRequiresRetryAndExpire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Priority set to emergency, but no retry or expire time supplied.")
    }
}

impl StdError for EmergencyNotificationRequiresRetryAndExpire {}

/// Neither the configuration nor the receiver has an application token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingApplicationToken;

impl fmt::Display for MissingApplicationToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "Pushover has no application token: set PUSHOVER_TOKEN, or give the receiver one with `with_application_token`.",
        )
    }
}

impl StdError for MissingApplicationToken {}

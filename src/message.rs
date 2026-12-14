use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::EmergencyNotificationRequiresRetryAndExpire;

/// A Pushover message, built the way the PHP package's `PushoverMessage` is.
///
/// ```
/// use laravel_pushover::PushoverMessage;
///
/// let message = PushoverMessage::create("The invoice has been paid.")
///     .title("Invoice paid")
///     .sound("incoming")
///     .low_priority()
///     .url("http://example.com/invoices", "Go to your invoices");
///
/// assert_eq!(message.priority, Some(PushoverMessage::LOW_PRIORITY));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PushoverMessage {
    /// The message text.
    pub content: String,
    /// One of [`FORMAT_PLAIN`](Self::FORMAT_PLAIN), [`FORMAT_HTML`](Self::FORMAT_HTML) or
    /// [`FORMAT_MONOSPACE`](Self::FORMAT_MONOSPACE).
    pub format: i32,
    pub title: Option<String>,
    /// A Unix timestamp shown as the message's time instead of when Pushover received it.
    pub timestamp: Option<i64>,
    pub priority: Option<i32>,
    /// Seconds between retries of an emergency message.
    pub retry: Option<i64>,
    /// Seconds after which Pushover stops retrying an emergency message.
    pub expire: Option<i64>,
    pub url: Option<String>,
    pub url_title: Option<String>,
    pub sound: Option<String>,
    /// A path or URL of an image to attach.
    pub image: Option<String>,
    /// A URL that Pushover calls when the user acknowledges an emergency message.
    pub callback: Option<String>,
    /// Seconds after which the message is deleted from the devices it reached.
    pub ttl: Option<i64>,
}

impl PushoverMessage {
    pub const FORMAT_PLAIN: i32 = 0;
    pub const FORMAT_HTML: i32 = 1;
    pub const FORMAT_MONOSPACE: i32 = 2;

    pub const LOWEST_PRIORITY: i32 = -2;
    pub const LOW_PRIORITY: i32 = -1;
    pub const NORMAL_PRIORITY: i32 = 0;
    pub const HIGH_PRIORITY: i32 = 1;
    pub const EMERGENCY_PRIORITY: i32 = 2;

    /// A message with this text.
    pub fn create(content: impl Into<String>) -> Self {
        Self::new(content)
    }

    /// A message with this text.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }

    /// Set the message text.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    /// Send the text as plain text, the default.
    #[must_use]
    pub fn plain(mut self) -> Self {
        self.format = Self::FORMAT_PLAIN;
        self
    }

    /// Send the text as [HTML](https://pushover.net/api#html).
    #[must_use]
    pub fn html(mut self) -> Self {
        self.format = Self::FORMAT_HTML;
        self
    }

    /// Send the text in a monospace font.
    #[must_use]
    pub fn monospace(mut self) -> Self {
        self.format = Self::FORMAT_MONOSPACE;
        self
    }

    /// Set the message title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the time shown on the message, as a Unix timestamp or a [`Timestamp`].
    #[must_use]
    pub fn time(mut self, time: impl IntoUnixTime) -> Self {
        self.timestamp = Some(time.into_unix_time());
        self
    }

    /// Set a [supplementary URL](https://pushover.net/api#urls) and its title, which may be
    /// empty.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>, title: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self.url_title = Some(title.into());
        self
    }

    /// Set the [notification sound](https://pushover.net/api#sounds).
    #[must_use]
    pub fn sound(mut self, sound: impl Into<String>) -> Self {
        self.sound = Some(sound.into());
        self
    }

    /// Attach the image at this path or URL. A relative path is read from the application's
    /// base path. When the image can't be read, is larger than 2.5 MB or isn't an image, the
    /// message is sent without it.
    #[must_use]
    pub fn image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Set the priority, with the retry and expiry times in seconds that an
    /// [emergency](Self::EMERGENCY_PRIORITY) message needs.
    ///
    /// An emergency message without both times fails the send, before anything is sent, with
    /// [`EmergencyNotificationRequiresRetryAndExpire`].
    #[must_use]
    pub fn priority(mut self, priority: i32, retry: Option<i64>, expire: Option<i64>) -> Self {
        self.priority = Some(priority);
        self.retry = retry;
        self.expire = expire;
        self
    }

    #[must_use]
    pub fn lowest_priority(self) -> Self {
        self.priority(Self::LOWEST_PRIORITY, None, None)
    }

    #[must_use]
    pub fn low_priority(self) -> Self {
        self.priority(Self::LOW_PRIORITY, None, None)
    }

    #[must_use]
    pub fn normal_priority(self) -> Self {
        self.priority(Self::NORMAL_PRIORITY, None, None)
    }

    #[must_use]
    pub fn high_priority(self) -> Self {
        self.priority(Self::HIGH_PRIORITY, None, None)
    }

    /// Set the emergency priority, retried every `retry` seconds until the user acknowledges it
    /// or `expire` seconds pass.
    #[must_use]
    pub fn emergency_priority(self, retry: i64, expire: i64) -> Self {
        self.priority(Self::EMERGENCY_PRIORITY, Some(retry), Some(expire))
    }

    /// Set the URL Pushover calls when the user acknowledges an emergency message.
    #[must_use]
    pub fn callback(mut self, url: impl Into<String>) -> Self {
        self.callback = Some(url.into());
        self
    }

    /// Set the [time to live](https://pushover.net/api#ttl) in seconds. Pushover ignores it for
    /// emergency messages.
    #[must_use]
    pub fn ttl(mut self, seconds: i64) -> Self {
        self.ttl = Some(seconds);
        self
    }

    /// The message's parameters, in the PHP package's order. A parameter that isn't set is
    /// `None`.
    pub fn to_array(&self) -> Vec<(&'static str, Option<String>)> {
        let flag = |format: i32| Some(u8::from(self.format == format).to_string());

        vec![
            ("message", Some(self.content.clone())),
            ("title", self.title.clone()),
            ("timestamp", self.timestamp.map(|time| time.to_string())),
            ("priority", self.priority.map(|priority| priority.to_string())),
            ("url", self.url.clone()),
            ("url_title", self.url_title.clone()),
            ("sound", self.sound.clone()),
            ("image", self.image.clone()),
            ("retry", self.retry.map(|retry| retry.to_string())),
            ("expire", self.expire.map(|expire| expire.to_string())),
            ("html", flag(Self::FORMAT_HTML)),
            ("monospace", flag(Self::FORMAT_MONOSPACE)),
            ("callback", self.callback.clone()),
            ("ttl", self.ttl.map(|ttl| ttl.to_string())),
        ]
    }

    /// Fail for an emergency message without its retry and expiry times.
    ///
    /// # Errors
    ///
    /// [`EmergencyNotificationRequiresRetryAndExpire`] when the priority is emergency and
    /// `retry` or `expire` is missing.
    pub fn check(&self) -> Result<(), EmergencyNotificationRequiresRetryAndExpire> {
        if self.priority == Some(Self::EMERGENCY_PRIORITY) && (self.retry.is_none() || self.expire.is_none()) {
            return Err(EmergencyNotificationRequiresRetryAndExpire);
        }

        Ok(())
    }
}

/// A time that [`PushoverMessage::time`] takes: a Unix timestamp in seconds or a [`Timestamp`].
pub trait IntoUnixTime {
    fn into_unix_time(self) -> i64;
}

impl IntoUnixTime for i64 {
    fn into_unix_time(self) -> i64 {
        self
    }
}

impl IntoUnixTime for Timestamp {
    fn into_unix_time(self) -> i64 {
        self.as_second()
    }
}

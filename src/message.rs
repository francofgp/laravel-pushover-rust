use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::PushoverError;

/// A Pushover message, with the PHP package's `PushoverMessage` methods.
///
/// ```
/// use laravel_pushover::{Priority, PushoverMessage};
///
/// let message = PushoverMessage::new("The invoice has been paid.")
///     .title("Invoice paid")
///     .sound("incoming")
///     .low_priority()
///     .url("http://example.com/invoices", "Go to your invoices");
///
/// assert_eq!(message.priority, Some(Priority::Low));
/// ```
///
/// The fields are public to read, for example in tests with `notification::fake()`. Build a message
/// with [`new`](Self::new) and the methods: new fields may be added in a minor release.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Stored", into = "Stored")]
#[non_exhaustive]
pub struct PushoverMessage {
    /// The message text.
    pub content: String,
    pub format: Format,
    pub title: Option<String>,
    /// A Unix timestamp shown as the message's time instead of when Pushover received it.
    pub timestamp: Option<i64>,
    pub priority: Option<Priority>,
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

/// How Pushover shows the message text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Format {
    #[default]
    Plain,
    /// [HTML](https://pushover.net/api#html).
    Html,
    Monospace,
}

/// A message's [priority](https://pushover.net/api#priority).
///
/// An emergency message repeats every `retry` seconds until the user acknowledges it or `expire`
/// seconds pass, so it can't be built without both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Lowest,
    Low,
    Normal,
    High,
    Emergency { retry: i64, expire: i64 },
}

impl Priority {
    /// The priority Pushover's API takes for this number, from -2 to 2, as the PHP package's
    /// `priority($priority, $retryTimeout, $expireAfter)` takes it.
    ///
    /// # Errors
    ///
    /// [`PushoverError::EmergencyRequiresRetryAndExpire`] for 2 without `retry` and `expire`, and
    /// [`PushoverError::InvalidPriority`] for numbers outside -2 to 2, which Pushover rejects.
    pub fn from_value(priority: i32, retry: Option<i64>, expire: Option<i64>) -> Result<Self, PushoverError> {
        match (priority, retry, expire) {
            (-2, ..) => Ok(Self::Lowest),
            (-1, ..) => Ok(Self::Low),
            (0, ..) => Ok(Self::Normal),
            (1, ..) => Ok(Self::High),
            (2, Some(retry), Some(expire)) => Ok(Self::Emergency { retry, expire }),
            (2, ..) => Err(PushoverError::EmergencyRequiresRetryAndExpire),
            (other, ..) => Err(PushoverError::InvalidPriority(other)),
        }
    }

    /// The number Pushover's API takes: -2 (lowest) to 2 (emergency).
    pub fn value(self) -> i32 {
        match self {
            Self::Lowest => -2,
            Self::Low => -1,
            Self::Normal => 0,
            Self::High => 1,
            Self::Emergency { .. } => 2,
        }
    }

    fn retry_and_expire(self) -> (Option<i64>, Option<i64>) {
        match self {
            Self::Emergency { retry, expire } => (Some(retry), Some(expire)),
            _ => (None, None),
        }
    }
}

impl PushoverMessage {
    /// Create a message with this text.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Self::default()
        }
    }

    /// Create a message with this text.
    #[deprecated(since = "0.2.0", note = "use `PushoverMessage::new`")]
    pub fn create(content: impl Into<String>) -> Self {
        Self::new(content)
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
        self.format = Format::Plain;
        self
    }

    /// Send the text as [HTML](https://pushover.net/api#html).
    #[must_use]
    pub fn html(mut self) -> Self {
        self.format = Format::Html;
        self
    }

    /// Send the text in a monospace font.
    #[must_use]
    pub fn monospace(mut self) -> Self {
        self.format = Format::Monospace;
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

    /// Set a [supplementary URL](https://pushover.net/api#urls) and its title, which may be empty.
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

    /// Attach the image at this path or URL. A relative path is read from the application's base
    /// path. When the image can't be read, is larger than 2.5 MB or isn't an image, the message is
    /// sent without it.
    #[must_use]
    pub fn image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Set the priority.
    #[must_use]
    pub fn priority(mut self, priority: Priority) -> Self {
        self.priority = Some(priority);
        self
    }

    #[must_use]
    pub fn lowest_priority(self) -> Self {
        self.priority(Priority::Lowest)
    }

    #[must_use]
    pub fn low_priority(self) -> Self {
        self.priority(Priority::Low)
    }

    #[must_use]
    pub fn normal_priority(self) -> Self {
        self.priority(Priority::Normal)
    }

    #[must_use]
    pub fn high_priority(self) -> Self {
        self.priority(Priority::High)
    }

    /// Set the emergency priority, retried every `retry` seconds until the user acknowledges it or
    /// `expire` seconds pass.
    #[must_use]
    pub fn emergency_priority(self, retry: i64, expire: i64) -> Self {
        self.priority(Priority::Emergency { retry, expire })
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

    /// The message's parameters, in the PHP package's order. A parameter that isn't set is `None`.
    pub(crate) fn to_array(&self) -> Vec<(&'static str, Option<String>)> {
        let flag = |format: Format| Some(u8::from(self.format == format).to_string());
        let (retry, expire) = self.priority.map_or((None, None), Priority::retry_and_expire);

        vec![
            ("message", Some(self.content.clone())),
            ("title", self.title.clone()),
            ("timestamp", self.timestamp.map(|time| time.to_string())),
            ("priority", self.priority.map(|priority| priority.value().to_string())),
            ("url", self.url.clone()),
            ("url_title", self.url_title.clone()),
            ("sound", self.sound.clone()),
            ("image", self.image.clone()),
            ("retry", retry.map(|retry| retry.to_string())),
            ("expire", expire.map(|expire| expire.to_string())),
            ("html", flag(Format::Html)),
            ("monospace", flag(Format::Monospace)),
            ("callback", self.callback.clone()),
            ("ttl", self.ttl.map(|ttl| ttl.to_string())),
        ]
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

/// How a queued notification stores a message: the shape 0.1 used, so jobs queued before an
/// upgrade still load.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    content: String,
    format: i32,
    title: Option<String>,
    timestamp: Option<i64>,
    priority: Option<i32>,
    retry: Option<i64>,
    expire: Option<i64>,
    url: Option<String>,
    url_title: Option<String>,
    sound: Option<String>,
    image: Option<String>,
    callback: Option<String>,
    ttl: Option<i64>,
}

impl From<PushoverMessage> for Stored {
    fn from(message: PushoverMessage) -> Self {
        let (retry, expire) = message.priority.map_or((None, None), Priority::retry_and_expire);

        Self {
            content: message.content,
            format: match message.format {
                Format::Plain => 0,
                Format::Html => 1,
                Format::Monospace => 2,
            },
            title: message.title,
            timestamp: message.timestamp,
            priority: message.priority.map(Priority::value),
            retry,
            expire,
            url: message.url,
            url_title: message.url_title,
            sound: message.sound,
            image: message.image,
            callback: message.callback,
            ttl: message.ttl,
        }
    }
}

impl TryFrom<Stored> for PushoverMessage {
    type Error = PushoverError;

    fn try_from(stored: Stored) -> Result<Self, Self::Error> {
        Ok(Self {
            content: stored.content,
            format: match stored.format {
                1 => Format::Html,
                2 => Format::Monospace,
                _ => Format::Plain,
            },
            title: stored.title,
            timestamp: stored.timestamp,
            priority: stored
                .priority
                .map(|priority| Priority::from_value(priority, stored.retry, stored.expire))
                .transpose()?,
            url: stored.url,
            url_title: stored.url_title,
            sound: stored.sound,
            image: stored.image,
            callback: stored.callback,
            ttl: stored.ttl,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_array_lists_every_parameter_in_the_php_order() {
        let message = PushoverMessage::new("Message text")
            .title("Message title")
            .emergency_priority(60, 600)
            .time(123_456_789)
            .sound("boing")
            .url("http://example.com", "Example Website")
            .monospace();

        let some = |value: &str| Some(value.to_owned());

        assert_eq!(
            message.to_array(),
            vec![
                ("message", some("Message text")),
                ("title", some("Message title")),
                ("timestamp", some("123456789")),
                ("priority", some("2")),
                ("url", some("http://example.com")),
                ("url_title", some("Example Website")),
                ("sound", some("boing")),
                ("image", None),
                ("retry", some("60")),
                ("expire", some("600")),
                ("html", some("0")),
                ("monospace", some("1")),
                ("callback", None),
                ("ttl", None),
            ]
        );
    }
}

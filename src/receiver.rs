use std::fmt;

use serde::{Deserialize, Serialize};

/// Who receives a Pushover message: a user or group key, optionally some of its devices, and an
/// application token that replaces the configured one.
///
/// A notifiable returns it from `Receives<Pushover>::route`. A plain key converts into a
/// receiver, and like a string route in the PHP package, it must be 30 characters long:
///
/// ```
/// use laravel_pushover::PushoverReceiver;
///
/// let from_key: PushoverReceiver = "uQiRzpo4DXghDmr9QzzfQu27cmVRsG".into();
///
/// let with_devices = PushoverReceiver::user_key("uQiRzpo4DXghDmr9QzzfQu27cmVRsG")
///     .to_device("iphone")
///     .to_device("desktop");
///
/// assert_eq!(with_devices.devices(), ["iphone", "desktop"]);
/// ```
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushoverReceiver {
    key: String,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    devices: Vec<String>,
    /// Whether the receiver came from a plain key, which the channel checks for length.
    #[serde(default)]
    plain_key: bool,
}

impl PushoverReceiver {
    /// Create a receiver with a user key.
    pub fn user_key(user_key: impl Into<String>) -> Self {
        Self {
            key: user_key.into(),
            token: None,
            devices: Vec::new(),
            plain_key: false,
        }
    }

    /// Create a receiver with a group key, which Pushover treats like a user key.
    pub fn group_key(group_key: impl Into<String>) -> Self {
        Self::user_key(group_key)
    }

    /// Create a receiver with a user key.
    #[deprecated(since = "0.2.0", note = "use `PushoverReceiver::user_key`")]
    pub fn with_user_key(user_key: impl Into<String>) -> Self {
        Self::user_key(user_key)
    }

    /// Create a receiver with a group key.
    #[deprecated(since = "0.2.0", note = "use `PushoverReceiver::group_key`")]
    pub fn with_group_key(group_key: impl Into<String>) -> Self {
        Self::group_key(group_key)
    }

    /// Send the message to this device, or to these devices.
    ///
    /// As in the PHP package, a list of devices goes before the devices already added.
    #[must_use]
    pub fn to_device(mut self, device: impl IntoDevices) -> Self {
        match device.into_devices() {
            Devices::One(device) => self.devices.push(device),
            Devices::Many(devices) => {
                self.devices.splice(0..0, devices);
            }
        }
        self
    }

    /// Send the message with this application token instead of the configured one.
    #[must_use]
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Send the message with this application token instead of the configured one.
    #[deprecated(since = "0.2.0", note = "use `PushoverReceiver::token`")]
    #[must_use]
    pub fn with_application_token(self, token: impl Into<String>) -> Self {
        self.token(token)
    }

    /// The user or group key.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The devices, in the order they're sent.
    pub fn devices(&self) -> &[String] {
        &self.devices
    }

    /// The receiver's own application token, if it has one.
    pub fn application_token(&self) -> Option<&str> {
        self.token.as_deref().filter(|token| !token.is_empty() && *token != "0")
    }

    /// Whether the receiver came from a plain key rather than a constructor.
    pub(crate) fn is_plain_key(&self) -> bool {
        self.plain_key
    }

    /// The receiver's parameters: `user`, then `device` and `token` when set.
    pub(crate) fn to_array(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("user", self.key.clone())];

        if !self.devices.is_empty() {
            params.push(("device", self.devices.join(",")));
        }

        if let Some(token) = self.application_token() {
            params.push(("token", token.to_owned()));
        }

        params
    }
}

impl From<String> for PushoverReceiver {
    fn from(key: String) -> Self {
        Self {
            plain_key: true,
            ..Self::user_key(key)
        }
    }
}

impl From<&str> for PushoverReceiver {
    fn from(key: &str) -> Self {
        key.to_owned().into()
    }
}

impl From<&String> for PushoverReceiver {
    fn from(key: &String) -> Self {
        key.clone().into()
    }
}

impl fmt::Debug for PushoverReceiver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushoverReceiver")
            .field("key", &self.key)
            .field("devices", &self.devices)
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

/// One device or a list of devices, for [`PushoverReceiver::to_device`].
pub enum Devices {
    One(String),
    Many(Vec<String>),
}

/// A device name, or a list of device names.
pub trait IntoDevices {
    fn into_devices(self) -> Devices;
}

impl IntoDevices for &str {
    fn into_devices(self) -> Devices {
        Devices::One(self.to_owned())
    }
}

impl IntoDevices for String {
    fn into_devices(self) -> Devices {
        Devices::One(self)
    }
}

impl IntoDevices for &String {
    fn into_devices(self) -> Devices {
        Devices::One(self.clone())
    }
}

impl<T: Into<String>> IntoDevices for Vec<T> {
    fn into_devices(self) -> Devices {
        Devices::Many(self.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<String>, const N: usize> IntoDevices for [T; N] {
    fn into_devices(self) -> Devices {
        Devices::Many(self.into_iter().map(Into::into).collect())
    }
}

impl<T: Clone + Into<String>> IntoDevices for &[T] {
    fn into_devices(self) -> Devices {
        Devices::Many(self.iter().cloned().map(Into::into).collect())
    }
}

/// The PHP package's `PushoverReceiverTest`, plus the queued JSON shape.
#[cfg(test)]
mod tests {
    use super::*;

    fn array(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
        pairs.iter().map(|(name, value)| (*name, (*value).to_owned())).collect()
    }

    #[test]
    fn it_can_set_up_a_receiver_with_an_user_key() {
        let receiver = PushoverReceiver::user_key("pushover-key");

        assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
    }

    #[test]
    fn it_can_set_up_a_receiver_with_a_group_key() {
        let receiver = PushoverReceiver::group_key("pushover-key");

        assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
    }

    #[test]
    fn it_can_send_the_message_to_a_single_device() {
        let receiver = PushoverReceiver::user_key("pushover-key").to_device("iphone");

        assert_eq!(
            receiver.to_array(),
            array(&[("user", "pushover-key"), ("device", "iphone")])
        );
    }

    #[test]
    fn it_can_send_the_message_to_multiple_devices() {
        let receiver = PushoverReceiver::user_key("pushover-key")
            .to_device("iphone")
            .to_device("desktop")
            .to_device("macbook");

        assert_eq!(
            receiver.to_array(),
            array(&[("user", "pushover-key"), ("device", "iphone,desktop,macbook")])
        );
    }

    #[test]
    fn it_can_send_the_message_to_multiple_devices_using_an_array() {
        let receiver = PushoverReceiver::user_key("pushover-key")
            .to_device(["iphone", "desktop"])
            .to_device("macbook");

        assert_eq!(
            receiver.to_array(),
            array(&[("user", "pushover-key"), ("device", "iphone,desktop,macbook")])
        );
    }

    #[test]
    fn a_list_of_devices_goes_before_the_devices_already_added() {
        let receiver = PushoverReceiver::user_key("pushover-key")
            .to_device("macbook")
            .to_device(vec!["iphone".to_owned(), "desktop".to_owned()]);

        assert_eq!(receiver.devices(), ["iphone", "desktop", "macbook"]);
    }

    #[test]
    fn it_can_set_the_application_token() {
        let receiver = PushoverReceiver::user_key("pushover-key").token("pushover-token");

        assert_eq!(
            receiver.to_array(),
            array(&[("user", "pushover-key"), ("token", "pushover-token")])
        );
    }

    #[test]
    fn it_can_set_the_application_token_and_multiple_devices() {
        let receiver = PushoverReceiver::user_key("pushover-key")
            .token("pushover-token")
            .to_device("iphone")
            .to_device("desktop");

        assert_eq!(
            receiver.to_array(),
            array(&[
                ("user", "pushover-key"),
                ("device", "iphone,desktop"),
                ("token", "pushover-token"),
            ])
        );
    }

    #[test]
    fn a_plain_key_converts_into_a_receiver() {
        let receiver: PushoverReceiver = "pushover-key".into();

        assert_eq!(receiver.key(), "pushover-key");
        assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
    }

    #[test]
    fn an_empty_token_is_left_out() {
        let receiver = PushoverReceiver::user_key("pushover-key").token("");

        assert_eq!(receiver.application_token(), None);
        assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
    }

    #[test]
    fn a_token_of_zero_is_left_out_like_in_php() {
        let receiver = PushoverReceiver::user_key("pushover-key").token("0");

        assert_eq!(receiver.application_token(), None);
        assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
    }

    #[test]
    fn debug_output_hides_the_token() {
        let receiver = PushoverReceiver::user_key("pushover-key").token("secret-token");

        assert!(!format!("{receiver:?}").contains("secret-token"));
    }

    #[test]
    fn a_receiver_survives_serialization() {
        let receiver = PushoverReceiver::from("pushover-key")
            .to_device("iphone")
            .token("pushover-token");
        let json = serde_json::to_string(&receiver).unwrap();

        assert_eq!(serde_json::from_str::<PushoverReceiver>(&json).unwrap(), receiver);
    }

    /// Queued notifications store the receiver as JSON: jobs queued by an earlier 0.1 release must still
    /// load, so the field names can't change.
    #[test]
    fn the_queued_json_shape_is_stable() {
        let receiver = PushoverReceiver::from("pushover-key")
            .to_device("iphone")
            .token("pushover-token");

        let pinned = serde_json::json!({
            "key": "pushover-key",
            "token": "pushover-token",
            "devices": ["iphone"],
            "plain_key": true,
        });

        assert_eq!(serde_json::to_value(&receiver).unwrap(), pinned);
        assert_eq!(serde_json::from_value::<PushoverReceiver>(pinned).unwrap(), receiver);
    }

    #[test]
    fn a_queued_receiver_with_only_a_key_still_loads() {
        let receiver: PushoverReceiver = serde_json::from_value(serde_json::json!({ "key": "pushover-key" })).unwrap();

        assert_eq!(receiver, PushoverReceiver::user_key("pushover-key"));
    }
}

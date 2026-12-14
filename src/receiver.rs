use std::fmt;

use serde::{Deserialize, Serialize};

/// Who receives a Pushover message: a user or group key, optionally some of its devices, and an
/// application token that replaces the configured one.
///
/// A notifiable returns it from `Receives<PushoverChannel>::route`. A plain key converts into a
/// receiver, and like a string route in the PHP package, it must be 30 characters long:
///
/// ```
/// use laravel_pushover::PushoverReceiver;
///
/// let from_key: PushoverReceiver = "uQiRzpo4DXghDmr9QzzfQu27cmVRsG".into();
///
/// let with_devices = PushoverReceiver::with_user_key("uQiRzpo4DXghDmr9QzzfQu27cmVRsG")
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
    /// A receiver with a user key.
    pub fn with_user_key(user_key: impl Into<String>) -> Self {
        Self {
            key: user_key.into(),
            token: None,
            devices: Vec::new(),
            plain_key: false,
        }
    }

    /// A receiver with a group key, which Pushover treats like a user key.
    pub fn with_group_key(group_key: impl Into<String>) -> Self {
        Self::with_user_key(group_key)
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
    pub fn with_application_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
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
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref().filter(|token| !token.is_empty())
    }

    /// Whether the receiver came from a plain key rather than a constructor.
    pub(crate) fn is_plain_key(&self) -> bool {
        self.plain_key
    }

    /// The receiver's parameters: `user`, then `device` and `token` when set.
    pub fn to_array(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![("user", self.key.clone())];

        if !self.devices.is_empty() {
            params.push(("device", self.devices.join(",")));
        }

        if let Some(token) = self.token() {
            params.push(("token", token.to_owned()));
        }

        params
    }
}

impl From<String> for PushoverReceiver {
    fn from(key: String) -> Self {
        Self {
            plain_key: true,
            ..Self::with_user_key(key)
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

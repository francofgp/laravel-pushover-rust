#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::notification;
use laravel::notification::Receives;
use laravel::testing::prelude::*;
use laravel_pushover::{PushoverChannel, PushoverMessage, PushoverReceiver, PushoverServiceProvider};

/// A key of the length Pushover's user and group keys have, as in the PHP package's tests.
pub const KEY: &str = "pushover-key-30characters-long";

pub const GLOBAL_TOKEN: &str = "global-application-token";

pub fn configure() -> ApplicationBuilder {
    configure_without_token().with_envs([("PUSHOVER_TOKEN", GLOBAL_TOKEN)])
}

pub fn configure_without_token() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("PUSHOVER_TOKEN", "")])
        .with_providers(|providers| {
            providers.add(PushoverServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}

/// A notifiable with whatever route the test gives it.
pub struct User {
    pub route: Option<PushoverReceiver>,
}

impl User {
    pub fn with_key(key: &str) -> Self {
        Self {
            route: Some(key.into()),
        }
    }

    pub fn with_receiver(receiver: PushoverReceiver) -> Self {
        Self { route: Some(receiver) }
    }
}

impl Receives<PushoverChannel> for User {
    fn route(&self) -> Option<PushoverReceiver> {
        self.route.clone()
    }
}

/// A notification that sends the message it holds.
pub struct Alert {
    pub message: PushoverMessage,
}

impl Alert {
    pub fn new(message: PushoverMessage) -> Self {
        Self { message }
    }
}

#[notification]
impl Alert {
    #[via(PushoverChannel)]
    fn pushover(&self, _user: &User) -> PushoverMessage {
        self.message.clone()
    }
}

/// The form fields of a request as `(name, value)` pairs, in the order they were sent.
pub fn fields(request: &laravel::http::client::Request) -> Vec<(String, String)> {
    request
        .data()
        .as_object()
        .expect("the request has form fields")
        .iter()
        .map(|(name, value)| (name.clone(), value.as_str().expect("a text form field").to_owned()))
        .collect()
}

/// `(name, value)` pairs from string literals.
pub fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

pub fn create_without_token() -> Application {
    configure_without_token().create()
}

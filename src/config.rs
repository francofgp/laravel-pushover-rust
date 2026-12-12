use std::fmt;

use laravel::config::{Config, Env, Section};
use laravel::foundation::ServiceProvider;

/// Pushover's settings, the PHP package's `services.pushover`.
#[derive(Clone, Section)]
pub struct PushoverConfig {
    /// The application token messages are sent with, unless the receiver has its own.
    #[env("PUSHOVER_TOKEN")]
    pub token: Option<String>,
}

impl fmt::Debug for PushoverConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PushoverConfig")
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

/// Reads [`PushoverConfig`] from the environment. Register it in `src/app.rs`:
///
/// ```
/// # use laravel::Application;
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_pushover::PushoverServiceProvider);
/// });
/// ```
pub struct PushoverServiceProvider;

impl ServiceProvider for PushoverServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}

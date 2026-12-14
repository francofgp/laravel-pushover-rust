use std::fmt;

use laravel::http::client;

use crate::error::{CouldNotSendNotification, PushoverError};
use crate::image;

/// Where the Pushover API receives messages.
pub const API_URL: &str = "https://api.pushover.net/1/messages.json";

/// The largest image attachment the API accepts, in bytes (<https://pushover.net/api#attachments>).
pub const IMAGE_SIZE_LIMIT: u64 = 2_621_440;

/// A client for Pushover's messages API, with an application token: the PHP package's `Pushover`.
///
/// The channel uses it. Call it directly to send parameters of your own:
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// use laravel_pushover::Client;
///
/// Client::new("azGDORePK8gMaC0QOYAMyEEuzJnyUi")
///     .send([
///         ("user", Some("uQiRzpo4DXghDmr9QzzfQu27cmVRsG".to_owned())),
///         ("message", Some("Backup finished".to_owned())),
///     ])
///     .await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    token: String,
}

impl Client {
    /// A client that sends with this application token.
    pub fn new(token: impl Into<String>) -> Self {
        Self { token: token.into() }
    }

    /// Send a message with these parameters.
    ///
    /// The client's token goes first, and a `token` parameter replaces it. A parameter that is
    /// `None` is sent empty. An `image` parameter isn't sent: the image at that path or URL is
    /// attached instead, unless it can't be read, is larger than [`IMAGE_SIZE_LIMIT`] or isn't
    /// an image.
    ///
    /// # Errors
    ///
    /// [`CouldNotSendNotification`] when Pushover answers with a 4xx or 5xx status, and
    /// [`PushoverError::ServiceCommunication`] when the request fails without an answer.
    ///
    /// # Panics
    ///
    /// Panics outside the application's context, like the HTTP client it uses: call it from a
    /// handler, a job, a listener or a command.
    pub async fn send<K>(
        &self,
        params: impl IntoIterator<Item = (K, Option<String>)>,
    ) -> laravel::Result<client::Response>
    where
        K: Into<String>,
    {
        let mut fields: Vec<(String, Option<String>)> = vec![("token".to_owned(), Some(self.token.clone()))];

        for (name, value) in params {
            let name = name.into();

            match fields.iter_mut().find(|(existing, _)| *existing == name) {
                Some(field) => field.1 = value,
                None => fields.push((name, value)),
            }
        }

        let mut attachment = None;
        let mut form = Vec::with_capacity(fields.len());

        for (name, value) in fields {
            if name == "image" {
                if let Some(image) = value.filter(|image| !image.is_empty()) {
                    attachment = image::attachment(&image).await;
                }
            } else {
                form.push((name, value.unwrap_or_default()));
            }
        }

        let mut request = client::post(API_URL).form(form);

        if let Some(attachment) = attachment {
            request = request.attach("attachment", attachment);
        }

        let response = request.await.map_err(PushoverError::ServiceCommunication)?;

        if response.failed() {
            return Err(CouldNotSendNotification::service_responded_with_an_error(response).into());
        }

        Ok(response)
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client").field("token", &"[redacted]").finish()
    }
}

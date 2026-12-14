//! The PHP package's `PushoverTest`: the request the client sends, its errors and the image.

mod common;

use common::{fields, pairs};
use laravel::http::Method;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_pushover::{API_URL, Client, CouldNotSendNotification, IMAGE_SIZE_LIMIT, PushoverError};
use serde_json::json;

const TOKEN: &str = "new-application-token-12345678";

fn pushover() -> Client {
    Client::new(TOKEN)
}

/// A directory under the system's temp directory, removed when dropped, even if the test fails.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("laravel-pushover-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn no_params() -> Vec<(&'static str, Option<String>)> {
    Vec::new()
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_request_to_pushover(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover().send(no_params()).await?;

    http.assert_sent_count(1);
    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.method(), Method::POST);
    assert_eq!(request.url(), API_URL);
    assert_eq!(fields(&request), pairs(&[("token", TOKEN)]));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_request_with_an_overridden_token(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover()
        .send([("token", Some("dynamic-application-token-1234".to_owned()))])
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(fields(&request), pairs(&[("token", "dynamic-application-token-1234")]));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_accept_parameters_for_a_send_request(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover()
        .send([("content", Some("content of message".to_owned()))])
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(
        fields(&request),
        pairs(&[("token", TOKEN), ("content", "content of message")])
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn parameters_without_a_value_are_sent_empty(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover()
        .send([("title", None), ("message", Some("text".to_owned()))])
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(
        fields(&request),
        pairs(&[("token", TOKEN), ("title", ""), ("message", "text")])
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_throws_an_exception_when_pushover_returns_an_error_with_invalid_json(_app: Application) {
    let _http = client::fake().with("api.pushover.net/*", client::response().status(400).body("not json"));

    let error = pushover().send(no_params()).await.unwrap_err();

    let error = error
        .downcast_ref::<CouldNotSendNotification>()
        .expect("a CouldNotSendNotification");
    assert_eq!(error.to_string(), "Pushover responded with an error (400)");
    assert_eq!(error.status(), Some(400));
}

#[laravel::test(app = common::create)]
async fn it_throws_an_exception_when_pushover_returns_an_error_with_valid_json(_app: Application) {
    let _http = client::fake().with(
        "api.pushover.net/*",
        client::response()
            .status(400)
            .json(json!({ "errors": ["error_message_1", "error_message_2"] })),
    );

    let error = pushover().send(no_params()).await.unwrap_err();

    assert!(error.is::<CouldNotSendNotification>());
    assert_eq!(
        error.to_string(),
        "Pushover responded with an error (400): error_message_1, error_message_2"
    );
}

#[laravel::test(app = common::create)]
async fn a_server_error_is_an_error_too(_app: Application) {
    let _http = client::fake().with("api.pushover.net/*", 500);

    let error = pushover().send(no_params()).await.unwrap_err();

    assert_eq!(
        error
            .downcast_ref::<CouldNotSendNotification>()
            .and_then(CouldNotSendNotification::status),
        Some(500)
    );
}

#[laravel::test(app = common::create)]
async fn the_error_keeps_the_response_so_the_queue_can_tell_a_refusal(_app: Application) {
    let _http = client::fake().with("api.pushover.net/*", client::response().status(400).body("{}"));

    let error = pushover().send(no_params()).await.unwrap_err();

    let permanent = error
        .chain()
        .filter_map(|source| source.downcast_ref::<client::Error>())
        .any(client::Error::is_permanent);
    assert!(permanent);
}

#[laravel::test(app = common::create)]
async fn it_throws_an_exception_when_pushover_returns_nothing(_app: Application) {
    let _http = client::fake().with("api.pushover.net/*", client::failed_connection());

    let error = pushover().send(no_params()).await.unwrap_err();

    assert!(matches!(
        error.downcast_ref(),
        Some(PushoverError::ServiceCommunication(_))
    ));
    assert!(
        error
            .to_string()
            .starts_with("The communication with Pushover failed because")
    );
}

#[laravel::test(app = common::create)]
async fn it_attaches_a_local_image(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover()
        .send([
            ("message", Some("text".to_owned())),
            ("image", Some("tests/fixtures/pixel.png".to_owned())),
        ])
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(fields(&request), pairs(&[("token", TOKEN), ("message", "text")]));
    assert!(request.has_file("attachment", "pixel.png"));
    assert_eq!(request.files().len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_attaches_an_image_from_an_absolute_path(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pixel.png");

    pushover().send([("image", Some(path.display().to_string()))]).await?;

    let [request] = http.sent().try_into().unwrap();
    assert!(request.has_file("attachment", "pixel.png"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_attaches_an_image_from_a_url(_app: Application) -> laravel::Result<()> {
    let png = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pixel.png")).unwrap();
    let http = client::fake()
        .with("images.example.com/*", client::response().body(png))
        .with("api.pushover.net/*", 200);

    pushover()
        .send([("image", Some("https://images.example.com/photos/sunset.png".to_owned()))])
        .await?;

    let request = http
        .sent()
        .into_iter()
        .find(|request| request.url() == API_URL)
        .unwrap();
    assert!(request.has_file("attachment", "sunset.png"));
    let png = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pixel.png")).unwrap();
    assert_eq!(request.files()[0].contents(), png.as_slice());
    assert_eq!(request.files()[0].content_type(), "image/png");
    assert_eq!(fields(&request), pairs(&[("token", TOKEN)]));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_it_is_not_an_image(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    pushover()
        .send([("image", Some("tests/fixtures/not-an-image.txt".to_owned()))])
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_the_file_is_too_large(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let dir = TempDir::new("too-large");
    let path = dir.0.join("large.png");
    let mut contents = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pixel.png")).unwrap();
    contents.resize(IMAGE_SIZE_LIMIT as usize + 1, 0);
    std::fs::write(&path, contents).unwrap();

    pushover().send([("image", Some(path.display().to_string()))]).await?;

    let [request] = http.sent().try_into().unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_the_download_announces_a_large_file(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with(
            "images.example.com/*",
            client::response()
                .header("content-length", &(IMAGE_SIZE_LIMIT + 1).to_string())
                .body("GIF89a"),
        )
        .with("api.pushover.net/*", 200);

    pushover()
        .send([("image", Some("https://images.example.com/large.gif".to_owned()))])
        .await?;

    let request = http
        .sent()
        .into_iter()
        .find(|request| request.url() == API_URL)
        .unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_the_download_is_too_large(_app: Application) -> laravel::Result<()> {
    let mut gif = b"GIF89a".to_vec();
    gif.resize(IMAGE_SIZE_LIMIT as usize + 1, 0);
    let http = client::fake()
        .with("images.example.com/*", client::response().body(gif))
        .with("api.pushover.net/*", 200);

    pushover()
        .send([("image", Some("https://images.example.com/large.gif".to_owned()))])
        .await?;

    let request = http
        .sent()
        .into_iter()
        .find(|request| request.url() == API_URL)
        .unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_it_cannot_be_downloaded(_app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .with("images.example.com/*", 404)
        .with("api.pushover.net/*", 200);

    pushover()
        .send([("image", Some("https://images.example.com/missing.png".to_owned()))])
        .await?;

    let request = http
        .sent()
        .into_iter()
        .find(|request| request.url() == API_URL)
        .unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_sends_without_the_image_when_the_path_does_not_exist(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.pushover.net/*", 200);

    pushover()
        .send([("image", Some("tests/fixtures/missing.png".to_owned()))])
        .await?;

    let request = http
        .sent()
        .into_iter()
        .find(|request| request.url() == API_URL)
        .unwrap();
    assert!(request.files().is_empty());

    Ok(())
}

#[test]
fn debug_output_hides_the_token() {
    assert!(!format!("{:?}", pushover()).contains(TOKEN));
}

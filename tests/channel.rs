//! The PHP package's `PushoverChannelTest`, `IntegrationTest` and `PushoverServiceProviderTest`,
//! through notifications sent by the application.

mod common;

use common::{Alert, GLOBAL_TOKEN, KEY, User, fields, pairs};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::{event, notification};
use laravel_pushover::{
    API_URL, CouldNotSendNotification, EmergencyNotificationRequiresRetryAndExpire, MissingApplicationToken,
    PushoverChannel, PushoverConfig, PushoverMessage, PushoverNotificationFailed, PushoverReceiver,
};

fn receiver_with_devices() -> PushoverReceiver {
    PushoverReceiver::with_user_key(KEY)
        .to_device("iphone")
        .to_device("desktop")
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_message_to_pushover(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_key(KEY))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.url(), API_URL);
    assert_eq!(request.data()["user"], KEY);
    assert_eq!(request.data()["token"], GLOBAL_TOKEN);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_message_to_pushover_using_a_pushover_receiver(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_receiver(receiver_with_devices()))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.data()["user"], KEY);
    assert_eq!(request.data()["device"], "iphone,desktop");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_fires_a_notification_failed_event_when_the_communication_with_pushover_failed(
    _app: Application,
) -> laravel::Result<()> {
    let _http = client::fake().with("api.pushover.net/*", client::failed_connection());
    let events = event::fake();

    notification::to(&User::with_key(KEY))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    events.assert_dispatched_where::<PushoverNotificationFailed>(|event| {
        event.receiver.key() == KEY
            && event.message.content == "text"
            && event
                .error
                .starts_with("The communication with Pushover failed because")
    });

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_does_not_send_a_message_when_notifiable_does_not_have_a_route(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User { route: None })
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_does_not_send_a_message_when_the_key_is_empty(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_key(""))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_key_of_zero_is_falsy_like_in_php(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_key("0"))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_length_counts_bytes_like_strlen(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let fifteen_two_byte_characters = "é".repeat(15);
    let thirty_characters = "é".repeat(30);

    notification::to(&User::with_key(&fifteen_two_byte_characters))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;
    let error = notification::to(&User::with_key(&thirty_characters))
        .send(Alert::new(PushoverMessage::create("text")))
        .await
        .unwrap_err();

    http.assert_sent_count(1);
    assert!(error.is::<CouldNotSendNotification>());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_empty_key_from_a_constructor_is_sent_like_in_php(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_receiver(PushoverReceiver::with_user_key("")))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.data()["user"], "");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_plain_key_must_be_30_characters_long(_app: Application) {
    let http = client::fake();

    let error = notification::to(&User::with_key("too-short"))
        .send(Alert::new(PushoverMessage::create("text")))
        .await
        .unwrap_err();

    assert!(error.is::<CouldNotSendNotification>());
    assert_eq!(
        error.to_string(),
        "Pushover key has wrong length. It needs to be 30 characters long."
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn a_receiver_built_with_a_constructor_skips_the_length_check(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_receiver(PushoverReceiver::with_group_key("group")))
        .send(Alert::new(PushoverMessage::create("text")))
        .await?;

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_error_response_fails_the_send(_app: Application) {
    let _http = client::fake().with(
        "api.pushover.net/*",
        client::response()
            .status(400)
            .json(serde_json::json!({ "errors": ["user identifier is invalid"] })),
    );
    let events = event::fake();

    let error = notification::to(&User::with_key(KEY))
        .send(Alert::new(PushoverMessage::create("text")))
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "Pushover responded with an error (400): user identifier is invalid"
    );
    events.assert_not_dispatched::<PushoverNotificationFailed>();
}

#[laravel::test(app = common::create)]
async fn an_emergency_without_retry_and_expire_fails_before_sending(_app: Application) {
    let http = client::fake();

    let error = notification::to(&User::with_key(KEY))
        .send(Alert::new(PushoverMessage::create("text").priority(
            PushoverMessage::EMERGENCY_PRIORITY,
            None,
            None,
        )))
        .await
        .unwrap_err();

    assert!(
        error
            .chain()
            .any(|source| source.is::<EmergencyNotificationRequiresRetryAndExpire>())
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create_without_token)]
async fn without_a_token_the_send_fails_before_calling_pushover(_app: Application) {
    let http = client::fake();

    let error = notification::to(&User::with_key(KEY))
        .send(Alert::new(PushoverMessage::create("text")))
        .await
        .unwrap_err();

    assert!(error.is::<MissingApplicationToken>());
    http.assert_nothing_sent();
}

#[laravel::test(app = common::create_without_token)]
async fn the_receiver_token_is_enough_without_a_configured_one(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_receiver(
        PushoverReceiver::with_user_key(KEY).with_application_token("receiver-token"),
    ))
    .send(Alert::new(PushoverMessage::create("text")))
    .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.data()["token"], "receiver-token");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_pushover_notification_with_a_global_token(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let message = PushoverMessage::new("Message text")
        .title("Message title")
        .emergency_priority(60, 600)
        .time(123_456_789)
        .sound("boing")
        .url("http://example.com", "Example Website");

    notification::to(&User::with_receiver(receiver_with_devices()))
        .send(Alert::new(message))
        .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(
        fields(&request),
        pairs(&[
            ("token", GLOBAL_TOKEN),
            ("message", "Message text"),
            ("title", "Message title"),
            ("timestamp", "123456789"),
            ("priority", "2"),
            ("url", "http://example.com"),
            ("url_title", "Example Website"),
            ("sound", "boing"),
            ("retry", "60"),
            ("expire", "600"),
            ("html", "0"),
            ("monospace", "0"),
            ("callback", ""),
            ("ttl", ""),
            ("user", KEY),
            ("device", "iphone,desktop"),
        ])
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn it_can_send_a_pushover_notification_with_an_overridden_token(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let message = PushoverMessage::new("Message <b>text</b>")
        .html()
        .title("Message title")
        .emergency_priority(60, 600)
        .time(123_456_789)
        .sound("boing")
        .url("http://example.com", "Example Website");

    notification::to(&User::with_receiver(
        receiver_with_devices().with_application_token("overridden-application-token"),
    ))
    .send(Alert::new(message))
    .await?;

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(
        fields(&request),
        pairs(&[
            ("token", "overridden-application-token"),
            ("message", "Message <b>text</b>"),
            ("title", "Message title"),
            ("timestamp", "123456789"),
            ("priority", "2"),
            ("url", "http://example.com"),
            ("url_title", "Example Website"),
            ("sound", "boing"),
            ("retry", "60"),
            ("expire", "600"),
            ("html", "1"),
            ("monospace", "0"),
            ("callback", ""),
            ("ttl", ""),
            ("user", KEY),
            ("device", "iphone,desktop"),
        ])
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_provider_reads_the_token_from_the_environment(_app: Application) {
    let config = laravel::config();

    assert_eq!(config.section::<PushoverConfig>().token.as_deref(), Some(GLOBAL_TOKEN));
    assert!(!format!("{:?}", config.section::<PushoverConfig>()).contains(GLOBAL_TOKEN));
}

#[laravel::test(app = common::create)]
async fn the_notification_fake_records_the_pushover_message(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = User::with_key(KEY);

    notification::to(&user)
        .send(Alert::new(PushoverMessage::create("Invoice paid").high_priority()))
        .await?;

    notifications.assert_sent_where::<Alert>(|sent| {
        sent.message::<PushoverChannel>()
            .is_some_and(|message| message.content == "Invoice paid" && message.priority == Some(1))
    });

    Ok(())
}

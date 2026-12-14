//! The PHP package's `PushoverMessageTest`, plus the parameters and the emergency check.

use laravel::time::Timestamp;
use laravel_pushover::{EmergencyNotificationRequiresRetryAndExpire, PushoverMessage};

#[test]
fn it_can_accept_a_message_when_constructing_a_message() {
    assert_eq!(PushoverMessage::new("message text").content, "message text");
}

#[test]
fn it_can_create_a_message() {
    assert_eq!(PushoverMessage::create(""), PushoverMessage::default());
}

#[test]
fn it_can_accept_a_message_when_creating_a_message() {
    assert_eq!(PushoverMessage::create("message text").content, "message text");
}

#[test]
fn it_can_set_content() {
    assert_eq!(
        PushoverMessage::default().content("message text").content,
        "message text"
    );
}

#[test]
fn it_can_set_the_message_format_to_plain() {
    let message = PushoverMessage::default().html().plain();

    assert_eq!(message.format, PushoverMessage::FORMAT_PLAIN);
}

#[test]
fn it_can_set_the_message_format_to_html() {
    assert_eq!(PushoverMessage::default().html().format, PushoverMessage::FORMAT_HTML);
}

#[test]
fn it_can_set_the_message_format_to_monospace() {
    assert_eq!(
        PushoverMessage::default().monospace().format,
        PushoverMessage::FORMAT_MONOSPACE
    );
}

#[test]
fn it_can_set_a_title() {
    assert_eq!(
        PushoverMessage::default().title("message title").title.as_deref(),
        Some("message title")
    );
}

#[test]
fn it_can_set_a_time() {
    assert_eq!(
        PushoverMessage::default().time(123_456_789).timestamp,
        Some(123_456_789)
    );
}

#[test]
fn it_can_set_a_time_from_a_timestamp() {
    let time = Timestamp::from_second(1_765_000_000).unwrap();

    assert_eq!(PushoverMessage::default().time(time).timestamp, Some(1_765_000_000));
}

#[test]
fn it_can_set_an_url() {
    let message = PushoverMessage::default().url("http://example.com", "");

    assert_eq!(message.url.as_deref(), Some("http://example.com"));
    assert_eq!(message.url_title.as_deref(), Some(""));
}

#[test]
fn it_can_set_an_url_with_a_title() {
    let message = PushoverMessage::default().url("http://example.com", "Go to example website");

    assert_eq!(message.url.as_deref(), Some("http://example.com"));
    assert_eq!(message.url_title.as_deref(), Some("Go to example website"));
}

#[test]
fn it_can_set_a_sound() {
    assert_eq!(
        PushoverMessage::default().sound("boing").sound.as_deref(),
        Some("boing")
    );
}

#[test]
fn it_can_set_an_image() {
    let message = PushoverMessage::default().image("https://example.com/image.png");

    assert_eq!(message.image.as_deref(), Some("https://example.com/image.png"));
}

#[test]
fn it_can_set_a_priority() {
    let message = PushoverMessage::default().priority(PushoverMessage::NORMAL_PRIORITY, None, None);

    assert_eq!(message.priority, Some(0));
}

#[test]
fn it_can_set_a_priority_with_retry_and_expire() {
    let message = PushoverMessage::default().priority(PushoverMessage::EMERGENCY_PRIORITY, Some(60), Some(600));

    assert_eq!(message.priority, Some(2));
    assert_eq!(message.retry, Some(60));
    assert_eq!(message.expire, Some(600));
}

#[test]
fn it_cannot_set_priority_to_emergency_when_not_providing_a_retry_and_expiry_time() {
    let message = PushoverMessage::default().priority(PushoverMessage::EMERGENCY_PRIORITY, None, None);

    assert_eq!(message.check(), Err(EmergencyNotificationRequiresRetryAndExpire));
    assert_eq!(
        EmergencyNotificationRequiresRetryAndExpire.to_string(),
        "Priority set to emergency, but no retry or expire time supplied."
    );
}

#[test]
fn an_emergency_needs_both_times() {
    let only_retry = PushoverMessage::default().priority(PushoverMessage::EMERGENCY_PRIORITY, Some(60), None);
    let only_expire = PushoverMessage::default().priority(PushoverMessage::EMERGENCY_PRIORITY, None, Some(600));

    assert!(only_retry.check().is_err());
    assert!(only_expire.check().is_err());
    assert!(PushoverMessage::default().emergency_priority(60, 600).check().is_ok());
    assert!(PushoverMessage::default().high_priority().check().is_ok());
}

#[test]
fn it_can_set_the_priority_to_the_lowest() {
    assert_eq!(PushoverMessage::default().lowest_priority().priority, Some(-2));
}

#[test]
fn it_can_set_the_priority_to_low() {
    assert_eq!(PushoverMessage::default().low_priority().priority, Some(-1));
}

#[test]
fn it_can_set_the_priority_to_normal() {
    assert_eq!(PushoverMessage::default().normal_priority().priority, Some(0));
}

#[test]
fn it_can_set_the_priority_to_high() {
    assert_eq!(PushoverMessage::default().high_priority().priority, Some(1));
}

#[test]
fn it_can_set_the_priority_to_emergency() {
    let message = PushoverMessage::default().emergency_priority(60, 600);

    assert_eq!(message.priority, Some(2));
    assert_eq!(message.retry, Some(60));
    assert_eq!(message.expire, Some(600));
}

#[test]
fn it_can_set_the_callback_url() {
    let message = PushoverMessage::default().callback("https://example.com/acknowledged");

    assert_eq!(message.callback.as_deref(), Some("https://example.com/acknowledged"));
}

#[test]
fn it_can_set_the_ttl() {
    assert_eq!(PushoverMessage::default().ttl(3600).ttl, Some(3600));
}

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

#[test]
fn a_message_survives_serialization() {
    let message = PushoverMessage::new("text").html().emergency_priority(30, 300).ttl(60);
    let json = serde_json::to_string(&message).unwrap();

    assert_eq!(serde_json::from_str::<PushoverMessage>(&json).unwrap(), message);
}

/// Queued notifications store the message as JSON: jobs queued by an earlier 0.1 release must still
/// load, so the field names can't change.
#[test]
fn the_queued_json_shape_is_stable() {
    let message = PushoverMessage::new("text")
        .title("title")
        .time(123)
        .emergency_priority(30, 300)
        .url("https://example.com", "Example")
        .sound("boing")
        .image("photo.png")
        .callback("https://example.com/ack")
        .ttl(60)
        .html();

    let pinned = serde_json::json!({
        "content": "text",
        "format": 1,
        "title": "title",
        "timestamp": 123,
        "priority": 2,
        "retry": 30,
        "expire": 300,
        "url": "https://example.com",
        "url_title": "Example",
        "sound": "boing",
        "image": "photo.png",
        "callback": "https://example.com/ack",
        "ttl": 60,
    });

    assert_eq!(serde_json::to_value(&message).unwrap(), pinned);
    assert_eq!(serde_json::from_value::<PushoverMessage>(pinned).unwrap(), message);
}

#[test]
fn a_queued_message_with_missing_fields_still_loads() {
    let message: PushoverMessage = serde_json::from_value(serde_json::json!({ "content": "text" })).unwrap();

    assert_eq!(message, PushoverMessage::new("text"));
}

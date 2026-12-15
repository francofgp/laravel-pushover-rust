//! The PHP package's `PushoverMessageTest`, plus priorities and the queued JSON shape.

use laravel::time::Timestamp;
use laravel_pushover::{Format, Priority, PushoverError, PushoverMessage};

#[test]
fn it_can_accept_a_message_when_constructing_a_message() {
    assert_eq!(PushoverMessage::new("message text").content, "message text");
}

#[test]
#[allow(deprecated)]
fn create_is_kept_for_php_muscle_memory() {
    assert_eq!(
        PushoverMessage::create("message text"),
        PushoverMessage::new("message text")
    );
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
    assert_eq!(PushoverMessage::default().html().plain().format, Format::Plain);
}

#[test]
fn it_can_set_the_message_format_to_html() {
    assert_eq!(PushoverMessage::default().html().format, Format::Html);
}

#[test]
fn it_can_set_the_message_format_to_monospace() {
    assert_eq!(PushoverMessage::default().monospace().format, Format::Monospace);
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
    assert_eq!(
        PushoverMessage::default().priority(Priority::Normal).priority,
        Some(Priority::Normal)
    );
}

#[test]
fn it_can_set_a_priority_with_retry_and_expire() {
    let message = PushoverMessage::default().priority(Priority::Emergency { retry: 60, expire: 600 });

    assert_eq!(message.priority, Some(Priority::Emergency { retry: 60, expire: 600 }));
}

#[test]
fn it_cannot_set_priority_to_emergency_when_not_providing_a_retry_and_expiry_time() {
    let error = Priority::from_value(2, None, None).unwrap_err();

    assert!(matches!(error, PushoverError::EmergencyRequiresRetryAndExpire));
    assert_eq!(
        error.to_string(),
        "Priority set to emergency, but no retry or expire time supplied."
    );
    assert!(Priority::from_value(2, Some(60), None).is_err());
    assert!(Priority::from_value(2, None, Some(600)).is_err());
}

#[test]
fn priorities_map_to_the_php_numbers() {
    for (value, priority) in [
        (-2, Priority::Lowest),
        (-1, Priority::Low),
        (0, Priority::Normal),
        (1, Priority::High),
        (2, Priority::Emergency { retry: 60, expire: 600 }),
    ] {
        assert_eq!(Priority::from_value(value, Some(60), Some(600)).unwrap(), priority);
        assert_eq!(priority.value(), value);
    }
    let error = Priority::from_value(3, None, None).unwrap_err();
    assert!(matches!(error, PushoverError::InvalidPriority(3)));
    assert_eq!(error.to_string(), "Pushover priorities go from -2 to 2, not 3.");
}

#[test]
fn it_can_set_the_priority_to_the_lowest() {
    assert_eq!(
        PushoverMessage::default().lowest_priority().priority,
        Some(Priority::Lowest)
    );
}

#[test]
fn it_can_set_the_priority_to_low() {
    assert_eq!(PushoverMessage::default().low_priority().priority, Some(Priority::Low));
}

#[test]
fn it_can_set_the_priority_to_normal() {
    assert_eq!(
        PushoverMessage::default().normal_priority().priority,
        Some(Priority::Normal)
    );
}

#[test]
fn it_can_set_the_priority_to_high() {
    assert_eq!(
        PushoverMessage::default().high_priority().priority,
        Some(Priority::High)
    );
}

#[test]
fn it_can_set_the_priority_to_emergency() {
    let message = PushoverMessage::default().emergency_priority(60, 600);

    assert_eq!(message.priority, Some(Priority::Emergency { retry: 60, expire: 600 }));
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

/// Queued notifications store the message as JSON. 0.2 keeps the shape 0.1 wrote, so jobs queued
/// before an upgrade still load.
#[test]
fn the_queued_json_shape_is_the_one_0_1_wrote() {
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

#[test]
fn a_queued_emergency_without_its_times_fails_to_load() {
    let stored = serde_json::json!({ "content": "text", "priority": 2 });

    assert!(serde_json::from_value::<PushoverMessage>(stored).is_err());
}

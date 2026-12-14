//! The PHP package's `PushoverReceiverTest`.

use laravel_pushover::PushoverReceiver;

fn array(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    pairs.iter().map(|(name, value)| (*name, (*value).to_owned())).collect()
}

#[test]
fn it_can_set_up_a_receiver_with_an_user_key() {
    let receiver = PushoverReceiver::with_user_key("pushover-key");

    assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
}

#[test]
fn it_can_set_up_a_receiver_with_a_group_key() {
    let receiver = PushoverReceiver::with_group_key("pushover-key");

    assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
}

#[test]
fn it_can_send_the_message_to_a_single_device() {
    let receiver = PushoverReceiver::with_user_key("pushover-key").to_device("iphone");

    assert_eq!(
        receiver.to_array(),
        array(&[("user", "pushover-key"), ("device", "iphone")])
    );
}

#[test]
fn it_can_send_the_message_to_multiple_devices() {
    let receiver = PushoverReceiver::with_user_key("pushover-key")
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
    let receiver = PushoverReceiver::with_user_key("pushover-key")
        .to_device(["iphone", "desktop"])
        .to_device("macbook");

    assert_eq!(
        receiver.to_array(),
        array(&[("user", "pushover-key"), ("device", "iphone,desktop,macbook")])
    );
}

#[test]
fn a_list_of_devices_goes_before_the_devices_already_added() {
    let receiver = PushoverReceiver::with_user_key("pushover-key")
        .to_device("macbook")
        .to_device(vec!["iphone".to_owned(), "desktop".to_owned()]);

    assert_eq!(receiver.devices(), ["iphone", "desktop", "macbook"]);
}

#[test]
fn it_can_set_the_application_token() {
    let receiver = PushoverReceiver::with_user_key("pushover-key").with_application_token("pushover-token");

    assert_eq!(
        receiver.to_array(),
        array(&[("user", "pushover-key"), ("token", "pushover-token")])
    );
}

#[test]
fn it_can_set_the_application_token_and_multiple_devices() {
    let receiver = PushoverReceiver::with_user_key("pushover-key")
        .with_application_token("pushover-token")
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
    let receiver = PushoverReceiver::with_user_key("pushover-key").with_application_token("");

    assert_eq!(receiver.token(), None);
    assert_eq!(receiver.to_array(), array(&[("user", "pushover-key")]));
}

#[test]
fn debug_output_hides_the_token() {
    let receiver = PushoverReceiver::with_user_key("pushover-key").with_application_token("secret-token");

    assert!(!format!("{receiver:?}").contains("secret-token"));
}

#[test]
fn a_receiver_survives_serialization() {
    let receiver = PushoverReceiver::from("pushover-key")
        .to_device("iphone")
        .with_application_token("pushover-token");
    let json = serde_json::to_string(&receiver).unwrap();

    assert_eq!(serde_json::from_str::<PushoverReceiver>(&json).unwrap(), receiver);
}

/// Queued notifications store the receiver as JSON: jobs queued by an earlier 0.1 release must still
/// load, so the field names can't change.
#[test]
fn the_queued_json_shape_is_stable() {
    let receiver = PushoverReceiver::from("pushover-key")
        .to_device("iphone")
        .with_application_token("pushover-token");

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

    assert_eq!(receiver, PushoverReceiver::with_user_key("pushover-key"));
}

//! Queued notifications: the receiver and the message go through the `database` queue and a
//! worker sends them, and a refusal from Pushover isn't retried.

mod common;

use common::{Alert, GLOBAL_TOKEN, KEY, User};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::{db, notification};
use laravel_pushover::{API_URL, PushoverMessage, PushoverReceiver};
use serde_json::json;

db::migrations!(fn queue_tables = "tests/fixtures/migrations/queue");

fn create() -> Application {
    common::configure()
        .with_envs([("QUEUE_CONNECTION", "database"), ("DATABASE_URL", "sqlite::memory:")])
        .with_migrations(queue_tables())
        .refresh_database()
        .create()
}

fn user() -> User {
    User::with_receiver(
        PushoverReceiver::with_user_key(KEY)
            .to_device("iphone")
            .with_application_token("receiver-token"),
    )
}

#[laravel::test(app = create)]
async fn a_queued_notification_is_sent_by_the_worker(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&user())
        .queue(Alert::new(
            PushoverMessage::create("Backup finished")
                .title("Backups")
                .emergency_priority(30, 300),
        ))
        .await?;

    http.assert_nothing_sent();
    app.assert_database_count("jobs", 1).await;

    app.command("queue:work --stop-when-empty").await.assert_successful();

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.url(), API_URL);
    assert_eq!(request.data()["token"], "receiver-token");
    assert_eq!(request.data()["user"], KEY);
    assert_eq!(request.data()["device"], "iphone");
    assert_eq!(request.data()["message"], "Backup finished");
    assert_eq!(request.data()["priority"], "2");
    app.assert_database_count("jobs", 0).await;

    Ok(())
}

#[laravel::test(app = create)]
async fn a_queued_notification_attaches_its_image_on_the_worker(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_key(KEY))
        .queue(Alert::new(
            PushoverMessage::create("With an image").image("tests/fixtures/pixel.png"),
        ))
        .await?;

    app.command("queue:work --stop-when-empty").await.assert_successful();

    let [request] = http.sent().try_into().unwrap();
    assert!(request.has_file("attachment", "pixel.png"));
    assert!(request.data().get("image").is_none());

    Ok(())
}

#[laravel::test(app = create)]
async fn a_refusal_fails_the_job_without_retrying(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "api.pushover.net/*",
        client::response()
            .status(400)
            .json(json!({ "errors": ["user identifier is invalid"] })),
    );

    notification::to(&User::with_key(KEY))
        .queue(Alert::new(PushoverMessage::create("text")))
        .await?;

    app.command("queue:work --stop-when-empty").await;

    http.assert_sent_count(1);
    app.assert_database_count("jobs", 0).await;
    app.assert_database_count("failed_jobs", 1).await;

    Ok(())
}

#[laravel::test(app = create)]
async fn a_server_error_is_retried_later(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.pushover.net/*", 503);

    notification::to(&User::with_key(KEY))
        .queue(Alert::new(PushoverMessage::create("text")))
        .await?;

    app.command("queue:work --stop-when-empty").await;

    http.assert_sent_count(1);
    app.assert_database_count("failed_jobs", 0).await;
    app.assert_database_has("jobs", json!({ "attempts": 1 })).await;

    Ok(())
}

#[laravel::test(app = create)]
async fn the_configured_token_is_read_by_the_worker(app: Application) -> laravel::Result<()> {
    let http = client::fake();

    notification::to(&User::with_key(KEY))
        .queue(Alert::new(PushoverMessage::create("text")))
        .await?;

    app.command("queue:work --stop-when-empty").await.assert_successful();

    let [request] = http.sent().try_into().unwrap();
    assert_eq!(request.data()["token"], GLOBAL_TOKEN);

    Ok(())
}

use cuttly::{Cuttly, CuttlyConfig, CuttlyServiceProvider, Error};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

const LINK: &str = "https://facebook.com/marxemi";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("CUTTLY_API_KEY", "regular-key"),
            ("CUTTLY_TEAM_API_KEY", "team-key"),
        ])
        .with_providers(|providers| {
            providers.add(CuttlyServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_provider_reads_the_keys_from_the_environment(app: Application) {
    let config = laravel::config().section::<CuttlyConfig>().clone();

    assert_eq!(config.key, "regular-key");
    assert_eq!(config.team_key, "team-key");
    assert!(app.resolve::<Cuttly>().await.regular().is_ok());
    assert!(cuttly::cuttly().await.unwrap().team().is_ok());
}

#[laravel::test]
async fn a_missing_key_is_an_invalid_api_key_error() {
    let app = configure()
        .with_envs([("CUTTLY_API_KEY", ""), ("CUTTLY_TEAM_API_KEY", "")])
        .create();

    app.scope(async || {
        let cuttly = cuttly::cuttly().await.unwrap();

        assert!(matches!(cuttly.regular(), Err(Error::InvalidApiKey(_))));
        assert!(matches!(cuttly.team(), Err(Error::InvalidApiKey(_))));
    })
    .await;
}

#[laravel::test(app = create)]
async fn the_regular_api_shortens_a_link(app: Application) {
    let http = client::fake().with(
        "cutt.ly/api/api.php*",
        json!({ "url": { "status": 7, "fullLink": LINK, "shortLink": "https://cutt.ly/john", "title": "Marx", "date": "2026-12-03" } }),
    );

    let link = app
        .resolve::<Cuttly>()
        .await
        .regular()
        .unwrap()
        .no_title()
        .public()
        .name("john")
        .shorten(LINK)
        .await
        .unwrap();

    assert_eq!(link.full_link, LINK);
    assert_eq!(link.short_link, "https://cutt.ly/john");
    http.assert_sent(|request| {
        let url = request.url();
        url.starts_with("https://cutt.ly/api/api.php?")
            && url.contains("key=regular-key")
            && url.contains("noTitle=1")
            && url.contains("public=1")
            && url.contains("name=john")
            && url.contains("short=https%3A%2F%2Ffacebook.com%2Fmarxemi")
    });
}

#[laravel::test(app = create)]
async fn the_regular_api_edits_and_deletes_a_link(app: Application) {
    let http = client::fake().with("cutt.ly/api/api.php*", json!({ "status": 1 }));
    let cuttly = app.resolve::<Cuttly>().await;

    let edit = cuttly
        .regular()
        .unwrap()
        .name("jane")
        .edit("https://cutt.ly/john")
        .await
        .unwrap();
    let delete = cuttly
        .regular()
        .unwrap()
        .delete("https://cutt.ly/jane")
        .await
        .unwrap();

    assert_eq!(edit.status, 1);
    assert_eq!(delete.status, 1);
    http.assert_sent(|request| {
        request.url().contains("delete=1") && request.url().contains("edit=https")
    });
}

#[laravel::test(app = create)]
async fn the_regular_api_gets_stats(app: Application) {
    let _http = client::fake().with(
        "cutt.ly/api/api.php*",
        json!({ "stats": { "status": 1, "clicks": 3, "fullLink": LINK, "shortLink": "https://cutt.ly/john", "facebook": 2, "devices": { "dev": [] } } }),
    );

    let stats = app
        .resolve::<Cuttly>()
        .await
        .regular()
        .unwrap()
        .stats("https://cutt.ly/john", Some("2026-01-01"), None)
        .await
        .unwrap();

    assert_eq!(stats.clicks, 3);
    assert_eq!(stats.facebook, 2);
    assert_eq!(stats.full_link, LINK);
    assert_eq!(stats.devices, json!({ "dev": [] }));
}

#[laravel::test(app = create)]
async fn the_team_api_uses_actions(app: Application) {
    let http = client::fake().with(
        "cutt.ly/team/API/index.php*",
        json!({ "status": 7, "fullLink": LINK, "shortLink": "https://cutt.ly/team-john" }),
    );

    let link = app
        .resolve::<Cuttly>()
        .await
        .team()
        .unwrap()
        .title("Marx")
        .domain("toneflix.link")
        .shorten(LINK)
        .await
        .unwrap();

    assert_eq!(link.short_link, "https://cutt.ly/team-john");
    http.assert_sent(|request| {
        let url = request.url();
        url.contains("key=team-key")
            && url.contains("action=shorten")
            && url.contains("title=Marx")
            && url.contains("domain=toneflix.link")
    });
}

#[laravel::test(app = create)]
async fn shorten_errors_map_to_the_php_messages(app: Application) {
    let _http = client::fake().with("cutt.ly/api/api.php*", json!({ "url": { "status": 3 } }));

    let error = app
        .resolve::<Cuttly>()
        .await
        .regular()
        .unwrap()
        .shorten(LINK)
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "The preferred link name you provided is already taken."
    );
}

#[laravel::test(app = create)]
async fn a_rejected_key_is_an_invalid_api_key_error(app: Application) {
    let _http = client::fake().with(
        "cutt.ly/api/api.php*",
        client::response()
            .status(401)
            .json(json!({ "auth": false })),
    );

    let error = app
        .resolve::<Cuttly>()
        .await
        .regular()
        .unwrap()
        .shorten(LINK)
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InvalidApiKey(_)));
}

#[laravel::test(app = create)]
async fn missing_stats_are_an_invalid_link_error(app: Application) {
    let _http = client::fake().with(
        "cutt.ly/team/API/index.php*",
        json!({ "stats": { "status": 0 } }),
    );

    let error = app
        .resolve::<Cuttly>()
        .await
        .team()
        .unwrap()
        .stats("https://cutt.ly/nope", None, None)
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "This shortened link does not exist.");
}

#[laravel::test(app = create)]
async fn edit_errors_map_to_the_php_messages(app: Application) {
    let _http = client::fake().with("cutt.ly/api/api.php*", json!({ "status": 3 }));

    let error = app
        .resolve::<Cuttly>()
        .await
        .regular()
        .unwrap()
        .edit("https://cutt.ly/nope")
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "The url does not exist or you do not own it."
    );
}

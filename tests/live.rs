//! Tests against the real Cutt.ly API, using the keys in `CUTTLY_API_KEY` and
//! `CUTTLY_TEAM_API_KEY`. They are ignored unless you ask for them.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cuttly::{Cuttly, CuttlyServiceProvider, Error};
use laravel::testing::prelude::*;

const LINK: &str = "https://facebook.com/marxemi";

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("CUTTLY_API_KEY", env("CUTTLY_API_KEY")),
            ("CUTTLY_TEAM_API_KEY", env("CUTTLY_TEAM_API_KEY")),
        ])
        .with_providers(|providers| {
            providers.add(CuttlyServiceProvider);
        })
        .create()
}

fn unique_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    format!("john{nanos}")
}

/// The short link that `short_link` becomes once its alias is changed to `name`.
fn renamed(short_link: &str, name: &str) -> String {
    let (base, _) = short_link.rsplit_once('/').unwrap();

    format!("{base}/{name}")
}

/// Pause for `CUTTLY_THROTTLE_SECONDS` so calls stay within the API's per-minute limit.
fn throttle() {
    let seconds = env("CUTTLY_THROTTLE_SECONDS").parse().unwrap_or(0);

    std::thread::sleep(Duration::from_secs(seconds));
}

/// Run calls against Cutt.ly, waiting out the rate limit and trying once more if it refuses them.
async fn run_live<T>(calls: impl AsyncFn() -> Result<T, Error>) -> T {
    throttle();

    let result = match calls().await {
        Err(Error::Failed { message, .. }) if message.contains("Too many requests") => {
            throttle();
            calls().await
        }
        result => result,
    };

    result.unwrap()
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_regular_api_shortens_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let link = run_live(async || {
        let link = cuttly
            .regular()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        cuttly.regular()?.delete(&link.short_link).await?;

        Ok(link)
    })
    .await;

    assert_eq!(link.full_link, LINK);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_regular_api_shortens_a_link_with_minimal_options(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let link = run_live(async || {
        let link = cuttly.regular()?.shorten(LINK).await?;
        cuttly.regular()?.delete(&link.short_link).await?;

        Ok(link)
    })
    .await;

    assert_eq!(link.full_link, LINK);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_regular_api_edits_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let edit = run_live(async || {
        let name = unique_name();
        let link = cuttly
            .regular()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        let edit = cuttly
            .regular()?
            .no_title()
            .name(&name)
            .edit(&link.short_link)
            .await?;
        cuttly
            .regular()?
            .delete(renamed(&link.short_link, &name))
            .await?;

        Ok(edit)
    })
    .await;

    assert_eq!(edit.status, 1);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_regular_api_deletes_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let delete = run_live(async || {
        let link = cuttly
            .regular()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;

        cuttly.regular()?.delete(&link.short_link).await
    })
    .await;

    assert_eq!(delete.status, 1);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_regular_api_gets_stats(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let (link, stats) = run_live(async || {
        let link = cuttly
            .regular()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        let stats = cuttly
            .regular()?
            .stats(&link.short_link, None, None)
            .await?;
        cuttly.regular()?.delete(&link.short_link).await?;

        Ok((link, stats))
    })
    .await;

    assert_eq!(stats.full_link, LINK);
    assert_eq!(stats.short_link, link.short_link);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_team_api_shortens_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let link = run_live(async || {
        let link = cuttly
            .team()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        cuttly.team()?.delete(&link.short_link).await?;

        Ok(link)
    })
    .await;

    assert_eq!(link.full_link, LINK);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_team_api_edits_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let edit = run_live(async || {
        let name = unique_name();
        let link = cuttly
            .team()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        let edit = cuttly
            .team()?
            .no_title()
            .name(&name)
            .edit(&link.short_link)
            .await?;
        cuttly
            .team()?
            .delete(renamed(&link.short_link, &name))
            .await?;

        Ok(edit)
    })
    .await;

    assert_eq!(edit.status, 1);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_team_api_deletes_a_link(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let delete = run_live(async || {
        let link = cuttly
            .team()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;

        cuttly.team()?.delete(&link.short_link).await
    })
    .await;

    assert_eq!(delete.status, 1);
}

#[laravel::test(app = create)]
#[ignore = "calls the live Cutt.ly API"]
async fn the_team_api_gets_stats(app: Application) {
    let cuttly = app.resolve::<Cuttly>().await;
    let (link, stats) = run_live(async || {
        let link = cuttly
            .team()?
            .no_title()
            .public()
            .name(unique_name())
            .shorten(LINK)
            .await?;
        let stats = cuttly.team()?.stats(&link.short_link, None, None).await?;
        cuttly.team()?.delete(&link.short_link).await?;

        Ok((link, stats))
    })
    .await;

    assert_eq!(stats.full_link, LINK);
    assert_eq!(stats.short_link, link.short_link);
}

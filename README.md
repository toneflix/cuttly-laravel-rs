# Cuttly Laravel for Rust

[![Run Tests](https://github.com/toneflix/cuttly-laravel-rs/actions/workflows/tests.yml/badge.svg)](https://github.com/toneflix/cuttly-laravel-rs/actions/workflows/tests.yml)
![Crates.io Version](https://img.shields.io/crates/v/cuttly-laravel)
![Crates.io Total Downloads](https://img.shields.io/crates/d/cuttly-laravel) 
![Crates.io License](https://img.shields.io/crates/l/cuttly-laravel)

A [Laravel Rust](https://laravel.com/rust) package for the [Cutt.ly](https://cutt.ly) link shortening API. It's the Rust port of [toneflix-code/cuttly-laravel](https://github.com/toneflix/cuttly-laravel), with the same Regular and Team APIs, options and error messages.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.2

## Installation

```shell
cargo add cuttly-laravel
```

Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(cuttly::CuttlyServiceProvider);
    })
```

Then set your keys in `.env`:

```dotenv
CUTTLY_API_KEY=
CUTTLY_TEAM_API_KEY=
```

To set them in code instead, override the section in `with_config`:

```rust
.with_config(|config, _| {
    config.section_mut::<cuttly::CuttlyConfig>().key = "my-key".into();
})
```

## Usage

Inject `Cuttly` into a handler, or call `cuttly::cuttly().await?` anywhere else. That's the counterpart of the PHP `Cuttly` facade.

```rust
use cuttly::Cuttly;
use laravel::container::Inject;

pub async fn shorten(cuttly: Inject<Cuttly>) -> laravel::Result<String> {
    // Regular API
    let link = cuttly.regular()?.no_title().public().name("my-link").shorten("https://example.com").await?;

    cuttly.regular()?.name("new-name").edit(&link.short_link).await?;
    let stats = cuttly.regular()?.stats(&link.short_link, Some("2026-01-01"), None).await?;
    cuttly.regular()?.delete(&link.short_link).await?;

    // Team API
    let team_link = cuttly.team()?.title("Example").domain("my.domain").shorten("https://example.com").await?;

    Ok(format!("{} has {} clicks", team_link.short_link, stats.clicks))
}
```

| PHP | Rust |
| --- | --- |
| `Cuttly::regular()` / `Cuttly::team()` | `cuttly.regular()?` / `cuttly.team()?` |
| `tag`, `source`, `unique`, `name`, `public` | same names |
| `noTitle()` / `userDomain()` | `no_title()` / `user_domain()` |
| `shorten`, `edit`, `delete` | same names, `async` |
| `stats($url, $from, $to)` | `stats(url, Option<&str>, Option<&str>)` |
| `InvalidApiKeyException` | `Error::InvalidApiKey` |
| `FailedRequestException` | `Error::Failed { message, code }` |

### Differences from the PHP package

- A shorten or edit response whose status is a known Cutt.ly error code returns an `Error` with the PHP package's message. The PHP package returned those as a response with that status.
- A response that isn't JSON is `Error::Failed { message: "No Data Available", code: 1 }`. The PHP package returned an empty `BaseResponse`.
- The nested `bots`, `refs` and `devices` stats stay as `serde_json::Value`, exactly as Cutt.ly sends them.

## Testing

```shell
cargo test
```

The tests fake Cutt.ly with `laravel::http::client::fake()`, so they don't need API keys or network access.

The tests in `tests/live.rs` call the real API and are ignored by default. To run them, set both keys and space the tests out to stay within Cutt.ly's rate limit:

```shell
CUTTLY_THROTTLE_SECONDS=61 cargo test --test live -- --ignored --test-threads=1
```

## License

MIT. See [LICENSE.md](LICENSE.md).

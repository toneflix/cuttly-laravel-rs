//! A Laravel Rust package for the [Cutt.ly](https://cutt.ly) link shortening API.
//!
//! This is the Rust port of the [`toneflix-code/cuttly-laravel`](https://github.com/toneflix/cuttly-laravel)
//! PHP package. Register [`CuttlyServiceProvider`] in your application, set `CUTTLY_API_KEY`
//! (and `CUTTLY_TEAM_API_KEY` for the Team API), then resolve [`Cuttly`] from the container:
//!
//! ```ignore
//! use cuttly::Cuttly;
//! use laravel::container::Inject;
//!
//! pub async fn shorten(cuttly: Inject<Cuttly>) -> laravel::Result<String> {
//!     let link = cuttly.regular()?.name("my-link").shorten("https://example.com").await?;
//!
//!     Ok(link.short_link)
//! }
//! ```

mod error;
mod provider;
mod request;
mod response;

pub use error::Error;
pub use provider::{CuttlyConfig, CuttlyServiceProvider};
pub use request::{Regular, Team};
pub use response::{BaseResponse, ShortenResponse, StatsResponse};

/// The Cutt.ly client, holding the Regular and Team API keys.
///
/// The service provider registers it as a singleton. You can also build one yourself with
/// [`Cuttly::new`] when you aren't using the container.
#[derive(Debug, Clone, Default)]
pub struct Cuttly {
    api_key: String,
    team_api_key: String,
}

impl Cuttly {
    /// Create a client with the given Regular and Team API keys. Pass an empty string for an
    /// API you don't use.
    pub fn new(api_key: impl Into<String>, team_api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            team_api_key: team_api_key.into(),
        }
    }

    /// The Regular API, available to every Cutt.ly user whatever their subscription plan.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidApiKey`] when no Regular API key is configured.
    pub fn regular(&self) -> Result<Regular, Error> {
        if self.api_key.is_empty() {
            return Err(Error::InvalidApiKey(
                "No Cutt.ly API key has been configured.".into(),
            ));
        }

        Ok(Regular::new(self.api_key.clone()))
    }

    /// The Team API, available to users on the Team plan or higher.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidApiKey`] when no Team API key is configured.
    pub fn team(&self) -> Result<Team, Error> {
        if self.team_api_key.is_empty() {
            return Err(Error::InvalidApiKey(
                "No Cutt.ly Team API key has been configured.".into(),
            ));
        }

        Ok(Team::new(self.team_api_key.clone()))
    }
}

/// Resolve the [`Cuttly`] client from the application container, the Rust counterpart of the
/// PHP package's `Cuttly` facade.
///
/// # Errors
///
/// Returns an error when [`CuttlyServiceProvider`] isn't registered.
pub async fn cuttly() -> laravel::Result<laravel::container::Inject<Cuttly>> {
    laravel::resolve::<Cuttly>().await
}

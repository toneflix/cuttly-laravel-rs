use laravel::http::client;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{self, Error, Operation};
use crate::response::{BaseResponse, ShortenResponse, StatsResponse};

const REGULAR_URL: &str = "https://cutt.ly/api/api.php";
const TEAM_URL: &str = "https://cutt.ly/team/API/index.php";

/// Options shared by the Regular and Team builders.
macro_rules! shared_options {
    () => {
        /// The tag to add to the shortened link.
        pub fn tag(mut self, tag: impl Into<String>) -> Self {
            self.query.push(("tag", tag.into()));
            self
        }

        /// Change the source URL of a shortened link.
        pub fn source(mut self, url: impl Into<String>) -> Self {
            self.query.push(("source", url.into()));
            self
        }

        /// Set a unique stat count for a short link.
        pub fn unique(mut self, unique: impl ToString) -> Self {
            self.query.push(("unique", unique.to_string()));
            self
        }

        /// Your desired short link alias, if it isn't already taken.
        pub fn name(mut self, name: impl Into<String>) -> Self {
            self.query.push(("name", name.into()));
            self
        }

        /// Skip fetching the page title, for a faster response. Available on the Team
        /// Enterprise plan.
        pub fn no_title(mut self) -> Self {
            self.query.push(("noTitle", "1".into()));
            self
        }

        /// Make the link's click stats public. Available from the Single plan.
        pub fn public(mut self) -> Self {
            self.query.push(("public", "1".into()));
            self
        }

        /// Delete a shortened link.
        ///
        /// # Errors
        ///
        /// Returns an [`Error`] when Cutt.ly can't delete the link.
        pub async fn delete(
            mut self,
            short_link: impl Into<String>,
        ) -> Result<BaseResponse, Error> {
            self.query.push(("delete", "1".into()));
            self.edit(short_link).await
        }
    };
}

/// A request to the Regular API, available to every Cutt.ly user.
#[derive(Debug, Clone)]
#[must_use = "a request does nothing until you call shorten, edit, stats or delete"]
pub struct Regular {
    key: String,
    query: Vec<(&'static str, String)>,
}

impl Regular {
    pub(crate) fn new(key: String) -> Self {
        Self {
            key,
            query: Vec::new(),
        }
    }

    shared_options!();

    /// Use the approved, active domain from your account. Available from the Single plan.
    pub fn user_domain(mut self) -> Self {
        self.query.push(("userDomain", "1".into()));
        self
    }

    /// Shorten a link.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when Cutt.ly can't shorten the link.
    pub async fn shorten(mut self, url: impl Into<String>) -> Result<ShortenResponse, Error> {
        self.query.push(("short", url.into()));
        let data = send(REGULAR_URL, &self.key, self.query, Operation::Shorten).await?;

        shorten_response(data.get("url").cloned().unwrap_or_default())
    }

    /// Edit a shortened link with the options set on this request.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when Cutt.ly can't save the change.
    pub async fn edit(mut self, short_link: impl Into<String>) -> Result<BaseResponse, Error> {
        self.query.push(("edit", short_link.into()));
        let data = send(REGULAR_URL, &self.key, self.query, Operation::Edit).await?;

        base_response(data)
    }

    /// Get the click statistics for a shortened link, optionally limited to dates between
    /// `from` and `to` (`YYYY-MM-DD`).
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the link doesn't exist or the key is invalid.
    pub async fn stats(
        mut self,
        short_link: impl Into<String>,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<StatsResponse, Error> {
        self.query.push(("stats", short_link.into()));
        push_dates(&mut self.query, from, to);
        let data = send(REGULAR_URL, &self.key, self.query, Operation::Stats).await?;

        stats_response(data)
    }
}

/// A request to the Team API, available on the Team plan or higher.
#[derive(Debug, Clone)]
#[must_use = "a request does nothing until you call shorten, edit, stats or delete"]
pub struct Team {
    key: String,
    query: Vec<(&'static str, String)>,
}

impl Team {
    pub(crate) fn new(key: String) -> Self {
        Self {
            key,
            query: Vec::new(),
        }
    }

    shared_options!();

    /// Change the title of a shortened link.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.query.push(("title", title.into()));
        self
    }

    /// The domain to use for a new short link.
    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.query.push(("domain", domain.into()));
        self
    }

    /// Shorten a link.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when Cutt.ly can't shorten the link.
    pub async fn shorten(mut self, url: impl Into<String>) -> Result<ShortenResponse, Error> {
        self.query.push(("action", "shorten".into()));
        self.query.push(("url", url.into()));
        let data = send(TEAM_URL, &self.key, self.query, Operation::Shorten).await?;

        shorten_response(data)
    }

    /// Edit a shortened link with the options set on this request.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when Cutt.ly can't save the change.
    pub async fn edit(mut self, short_link: impl Into<String>) -> Result<BaseResponse, Error> {
        self.query.push(("action", "edit".into()));
        self.query.push(("url", short_link.into()));
        let data = send(TEAM_URL, &self.key, self.query, Operation::Edit).await?;

        base_response(data)
    }

    /// Get the click statistics for a shortened link, optionally limited to dates between
    /// `from` and `to` (`YYYY-MM-DD`).
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the link doesn't exist or the key is invalid.
    pub async fn stats(
        mut self,
        short_link: impl Into<String>,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Result<StatsResponse, Error> {
        self.query.push(("action", "stats".into()));
        self.query.push(("url", short_link.into()));
        push_dates(&mut self.query, from, to);
        let data = send(TEAM_URL, &self.key, self.query, Operation::Stats).await?;

        stats_response(data)
    }
}

fn push_dates(query: &mut Vec<(&'static str, String)>, from: Option<&str>, to: Option<&str>) {
    if let Some(from) = from {
        query.push(("date_from", from.to_owned()));
    }

    if let Some(to) = to {
        query.push(("date_to", to.to_owned()));
    }
}

/// Send the request and return the decoded JSON body, turning Cutt.ly's error answers into
/// [`Error`]s.
async fn send(
    url: &str,
    key: &str,
    query: Vec<(&'static str, String)>,
    operation: Operation,
) -> Result<Value, Error> {
    let mut params = vec![("key", key.to_owned())];
    params.extend(query);

    let response = client::get(url).query(&params).accept_json().await?;
    let body = response.text();

    if response.client_error() || response.server_error() {
        return Err(error::from_body(operation, &body));
    }

    match serde_json::from_str::<Value>(&body) {
        Ok(Value::String(_)) => Err(error::from_body(operation, &body)),
        Ok(data) => Ok(data),
        Err(_) => Err(Error::failed("No Data Available", 1)),
    }
}

fn decode<T: DeserializeOwned>(data: Value) -> Result<T, Error> {
    serde_json::from_value(data).map_err(|error| Error::failed(error.to_string(), 1))
}

fn status(data: &Value) -> Option<i64> {
    data.get("status")
        .and_then(|status| status.as_i64().or_else(|| status.as_str()?.parse().ok()))
}

fn shorten_response(data: Value) -> Result<ShortenResponse, Error> {
    if let Some(error) =
        status(&data).and_then(|status| error::from_status(Operation::Shorten, status))
    {
        return Err(error);
    }

    decode(data)
}

fn base_response(data: Value) -> Result<BaseResponse, Error> {
    if let Some(error) =
        status(&data).and_then(|status| error::from_status(Operation::Edit, status))
    {
        return Err(error);
    }

    decode(data)
}

fn stats_response(data: Value) -> Result<StatsResponse, Error> {
    match data.get("stats") {
        Some(stats)
            if stats
                .get("status")
                .is_none_or(|status| status.as_i64() == Some(1)) =>
        {
            decode(stats.clone())
        }
        Some(stats) => Err(error::from_body(Operation::Stats, &stats.to_string())),
        None => Err(error::from_body(Operation::Stats, &data.to_string())),
    }
}

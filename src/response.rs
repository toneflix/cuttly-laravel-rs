use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The response to an edit or delete request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BaseResponse {
    /// The status Cutt.ly returned. `1` means the change was saved.
    pub status: i64,
    /// An error message, when Cutt.ly sent one.
    pub error: Option<String>,
}

/// The response to a shorten request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShortenResponse {
    /// The status Cutt.ly returned. `7` means the link was shortened.
    pub status: i64,
    /// The date the link was shortened.
    pub date: String,
    /// The title of the linked page.
    pub title: String,
    /// The original link.
    pub full_link: String,
    /// The shortened link.
    pub short_link: String,
}

/// The click statistics for a shortened link.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StatsResponse {
    /// Total number of clicks.
    pub clicks: i64,
    /// The date the link was shortened.
    pub date: String,
    /// The title of the linked page.
    pub title: String,
    /// The original link.
    pub full_link: String,
    /// The shortened link.
    pub short_link: String,
    /// Clicks from Facebook.
    pub facebook: i64,
    /// Clicks from Twitter.
    pub twitter: i64,
    /// Clicks from LinkedIn.
    pub linkedin: i64,
    /// Other clicks.
    pub rest: i64,
    /// Clicks from bots, as Cutt.ly returns them.
    pub bots: Value,
    /// Referrers, as Cutt.ly returns them.
    pub refs: Value,
    /// Clicks by device, country, system, browser, language and brand, as Cutt.ly returns them.
    pub devices: Value,
}

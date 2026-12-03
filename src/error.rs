use serde_json::Value;

/// An error from the Cutt.ly API, mirroring the PHP package's exceptions.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API key is missing or Cutt.ly rejected it (`InvalidApiKeyException` in PHP).
    #[error("{0}")]
    InvalidApiKey(String),

    /// Cutt.ly answered with an error status (`FailedRequestException` in PHP). `code` is
    /// `400` for a known Cutt.ly status and `1` when the response wasn't JSON.
    #[error("{message}")]
    Failed { message: String, code: u16 },

    /// The request could not be sent or its response could not be read.
    #[error(transparent)]
    Http(#[from] laravel::http::client::Error),
}

impl Error {
    pub(crate) fn failed(message: impl Into<String>, code: u16) -> Self {
        Self::Failed {
            message: message.into(),
            code,
        }
    }
}

/// Which API call failed, which decides how its status code is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    Shorten,
    Edit,
    Stats,
}

fn int(value: Option<&Value>) -> Option<i64> {
    value.and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
}

/// Turn an error body from Cutt.ly into an [`Error`], as the PHP package's `Thrower` does.
pub(crate) fn from_body(operation: Operation, body: &str) -> Error {
    let Ok(json) = serde_json::from_str::<Value>(body) else {
        return Error::failed(body, 1);
    };

    let case = match operation {
        Operation::Shorten if json.get("auth").is_some() => 4,
        Operation::Shorten => int(json.get("code"))
            .or_else(|| int(json.pointer("/url/status")))
            .unwrap_or(0),
        Operation::Edit => int(json.get("code"))
            .or_else(|| int(json.get("status")))
            .unwrap_or(0),
        Operation::Stats => int(json.get("status")).unwrap_or(0),
    };

    from_status(operation, case).unwrap_or_else(|| Error::failed(json.to_string(), 400))
}

/// The error for a Cutt.ly status code, or `None` when the code is unknown.
pub(crate) fn from_status(operation: Operation, status: i64) -> Option<Error> {
    let invalid_key = || Error::InvalidApiKey("Invalid api key provided.".into());
    let failed = |message: &str| Some(Error::failed(message, 400));

    match (operation, status) {
        (Operation::Shorten, 1) => failed("The link you provided has already been shortened."),
        (Operation::Shorten, 2) => failed("The link you provided is not a link."),
        (Operation::Shorten, 3) => failed("The preferred link name you provided is already taken."),
        (Operation::Shorten, 4) => Some(invalid_key()),
        (Operation::Shorten, 5) => failed("The link you provided includes invalid characters"),
        (Operation::Shorten, 6) => failed("The link you provided is from a blocked domain."),
        (Operation::Shorten, 8) => {
            failed("You have reached your monthly link limit, please Upgrade.")
        }
        (Operation::Edit, 2) => failed("Could not save in database."),
        (Operation::Edit, 3) => failed("The url does not exist or you do not own it."),
        (Operation::Edit, 4) => failed("The url didn't pass the validation."),
        (Operation::Stats, 0) => failed("This shortened link does not exist."),
        (Operation::Stats, 2) => Some(invalid_key()),
        _ => None,
    }
}

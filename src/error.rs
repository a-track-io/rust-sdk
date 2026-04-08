use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum ATrackError {
    EventRequired,
    Http(String),
    Json(serde_json::Error),
}

impl Display for ATrackError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EventRequired => write!(f, "a-track rust sdk requires event name"),
            Self::Http(message) => write!(f, "{message}"),
            Self::Json(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for ATrackError {}

impl From<serde_json::Error> for ATrackError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

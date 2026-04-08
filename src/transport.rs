use crate::error::ATrackError;
use serde::Serialize;

pub trait Transport: Send + Sync {
    fn send<T: Serialize>(&self, path: &str, body: &T) -> Result<(), ATrackError>;
}

pub struct DefaultTransport {
    api_origin: String,
    public_key: String,
}

impl DefaultTransport {
    pub fn new(public_key: impl Into<String>, geo: Option<&str>) -> Self {
        Self {
            api_origin: resolve_api_origin(geo),
            public_key: public_key.into(),
        }
    }
}

impl Transport for DefaultTransport {
    fn send<T: Serialize>(&self, path: &str, body: &T) -> Result<(), ATrackError> {
        let url = format!("{}{}", self.api_origin, path);
        let response = ureq::post(&url)
            .set("content-type", "application/json")
            .set("x-a-track-key", &self.public_key)
            .send_json(body);

        match response {
            Ok(_) => Ok(()),
            Err(err) => Err(ATrackError::Http(format!("a-track rust sdk request failed: {err}"))),
        }
    }
}

fn resolve_api_origin(geo: Option<&str>) -> String {
    match geo {
        Some(geo) if !geo.is_empty() => format!("https://{geo}.api.a-track.io"),
        _ => "https://api.a-track.io".to_string(),
    }
}

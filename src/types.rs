use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

pub type AttributeValue = Value;
pub type Attributes = HashMap<String, AttributeValue>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UrlContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClientContext {
    #[serde(rename = "ipAddress", skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    #[serde(rename = "userAgent", skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(rename = "timezoneOffsetMinutes", skip_serializing_if = "Option::is_none")]
    pub timezone_offset_minutes: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InitPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<UrlContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<ClientContext>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub uuid: String,
    pub attributes: Attributes,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserResult {
    pub uuid: String,
    #[serde(rename = "isNewUser")]
    pub is_new_user: bool,
    pub profile: UserProfile,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventPayload {
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<InitPayload>,
}

#[derive(Debug, Clone, Default)]
pub struct UserUpsertPayload {
    pub uuid: Option<String>,
    pub attributes: Option<Attributes>,
    pub mode: Option<String>,
    pub context: Option<InitPayload>,
}

#[derive(Debug, Clone, Default)]
pub struct RequestContextInput {
    pub url: Option<String>,
    pub referer: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub timezone_offset_minutes: Option<i32>,
    pub language: Option<String>,
    pub platform: Option<String>,
    pub uuid: Option<String>,
    pub user_attributes: Option<Attributes>,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub public_key: String,
    pub geo: Option<String>,
    pub init_endpoint: String,
    pub attributes_endpoint: String,
    pub event_endpoint: String,
    pub storage_key: Option<String>,
    pub init: Option<InitPayload>,
}

impl Options {
    pub fn new(public_key: impl Into<String>) -> Self {
        Self {
            public_key: public_key.into(),
            geo: None,
            init_endpoint: "/init".to_string(),
            attributes_endpoint: "/attributes".to_string(),
            event_endpoint: "/event".to_string(),
            storage_key: None,
            init: None,
        }
    }
}

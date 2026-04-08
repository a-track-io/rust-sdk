use crate::types::{ClientContext, InitPayload, RequestContextInput, UrlContext, UserContext};

pub fn merge_context(base: Option<&InitPayload>, extra: Option<&InitPayload>) -> InitPayload {
    let mut merged = base.cloned().unwrap_or_default();

    if let Some(extra) = extra {
        if let Some(extra_url) = &extra.url {
            let current = merged.url.get_or_insert_with(UrlContext::default);
            if extra_url.raw.is_some() {
                current.raw = extra_url.raw.clone();
            }
            if extra_url.href.is_some() {
                current.href = extra_url.href.clone();
            }
            if extra_url.path.is_some() {
                current.path = extra_url.path.clone();
            }
            if extra_url.query.is_some() {
                current.query = extra_url.query.clone();
            }
            if extra_url.hash.is_some() {
                current.hash = extra_url.hash.clone();
            }
            if extra_url.referer.is_some() {
                current.referer = extra_url.referer.clone();
            }
        }

        if let Some(extra_client) = &extra.client {
            let current = merged.client.get_or_insert_with(ClientContext::default);
            if extra_client.ip_address.is_some() {
                current.ip_address = extra_client.ip_address.clone();
            }
            if extra_client.user_agent.is_some() {
                current.user_agent = extra_client.user_agent.clone();
            }
            if extra_client.locale.is_some() {
                current.locale = extra_client.locale.clone();
            }
            if extra_client.timezone.is_some() {
                current.timezone = extra_client.timezone.clone();
            }
            if extra_client.timezone_offset_minutes.is_some() {
                current.timezone_offset_minutes = extra_client.timezone_offset_minutes;
            }
            if extra_client.language.is_some() {
                current.language = extra_client.language.clone();
            }
            if extra_client.platform.is_some() {
                current.platform = extra_client.platform.clone();
            }
        }

        if let Some(extra_user) = &extra.user {
            let current = merged.user.get_or_insert_with(UserContext::default);
            if extra_user.uuid.is_some() {
                current.uuid = extra_user.uuid.clone();
            }

            let mut attrs = current.attributes.clone().unwrap_or_default();
            if let Some(extra_attrs) = &extra_user.attributes {
                for (key, value) in extra_attrs {
                    attrs.insert(key.clone(), value.clone());
                }
            }
            current.attributes = Some(attrs);
        }
    }

    merged
}

pub fn build_rust_init_payload(input: RequestContextInput) -> InitPayload {
    InitPayload {
        url: Some(UrlContext {
            raw: input.url,
            referer: input.referer,
            ..Default::default()
        }),
        client: Some(ClientContext {
            ip_address: input.ip_address,
            user_agent: input.user_agent,
            locale: input.locale,
            timezone: input.timezone,
            timezone_offset_minutes: input.timezone_offset_minutes,
            language: input.language,
            platform: input.platform,
        }),
        user: Some(UserContext {
            uuid: input.uuid,
            attributes: input.user_attributes,
        }),
    }
}

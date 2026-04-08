use crate::context::merge_context;
use crate::error::ATrackError;
use crate::storage::{MemoryStorage, Storage};
use crate::transport::{DefaultTransport, Transport};
use crate::types::{Attributes, CreateUserResult, EventPayload, InitPayload, Options, UserProfile, UserUpsertPayload};
use crate::utils::{create_uuid, merge_attributes, now_iso};
use crate::version::SDK_VERSION;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedState {
    uuid: String,
    profile: UserProfile,
    context: InitPayload,
}

pub struct ATrackSdk<S: Storage = MemoryStorage, T: Transport = DefaultTransport> {
    storage: S,
    transport: T,
    storage_key: String,
    init_endpoint: String,
    attributes_endpoint: String,
    event_endpoint: String,
    default_init: Option<InitPayload>,
    state: Option<PersistedState>,
}

impl ATrackSdk<MemoryStorage, DefaultTransport> {
    pub fn new(options: Options) -> Self {
        let storage_key = options
            .storage_key
            .clone()
            .unwrap_or_else(|| format!("a-track:{}", options.public_key));

        Self {
            storage: MemoryStorage::new(),
            transport: DefaultTransport::new(options.public_key, options.geo.as_deref()),
            storage_key,
            init_endpoint: options.init_endpoint,
            attributes_endpoint: options.attributes_endpoint,
            event_endpoint: options.event_endpoint,
            default_init: options.init,
            state: None,
        }
    }
}

impl<S: Storage, T: Transport> ATrackSdk<S, T> {
    pub fn with_parts(options: Options, storage: S, transport: T) -> Self {
        let storage_key = options
            .storage_key
            .clone()
            .unwrap_or_else(|| format!("a-track:{}", options.public_key));

        Self {
            storage,
            transport,
            storage_key,
            init_endpoint: options.init_endpoint,
            attributes_endpoint: options.attributes_endpoint,
            event_endpoint: options.event_endpoint,
            default_init: options.init,
            state: None,
        }
    }

    pub fn init(&mut self, payload: Option<InitPayload>) -> Result<CreateUserResult, ATrackError> {
        self.load_state();
        let payload = payload.unwrap_or_default();

        self.upsert_init(UserUpsertPayload {
            uuid: payload.user.as_ref().and_then(|user| user.uuid.clone()),
            attributes: payload.user.as_ref().and_then(|user| user.attributes.clone()),
            mode: Some("merge".to_string()),
            context: Some(merge_context(self.default_init.as_ref(), Some(&payload))),
        })
    }

    pub fn set_attributes(
        &mut self,
        attributes: Attributes,
        replace: bool,
    ) -> Result<UserProfile, ATrackError> {
        self.load_state();

        let uuid = self
            .get_uuid()
            .unwrap_or_else(create_uuid);

        if self.state.as_ref().map(|state| state.uuid.as_str()) != Some(uuid.as_str()) {
            self.upsert_init(UserUpsertPayload {
                uuid: Some(uuid.clone()),
                ..Default::default()
            })?;
        }

        let profile = self.state.as_ref().map(|state| state.profile.clone());
        let timestamp = now_iso();
        let next_profile = UserProfile {
            uuid: uuid.clone(),
            attributes: merge_attributes(
                profile.as_ref().map(|p| &p.attributes),
                Some(&attributes),
                replace,
            ),
            created_at: profile
                .as_ref()
                .map(|p| p.created_at.clone())
                .unwrap_or_else(|| timestamp.clone()),
            updated_at: timestamp,
        };

        let body = serde_json::json!({
            "sdkVersion": SDK_VERSION,
            "uuid": uuid,
            "mode": if replace { "replace" } else { "merge" },
            "attributes": attributes,
            "profile": next_profile,
        });
        self.transport.send(&self.attributes_endpoint, &body)?;

        self.state = Some(PersistedState {
            uuid: next_profile.uuid.clone(),
            profile: next_profile.clone(),
            context: self
                .state
                .as_ref()
                .map(|state| state.context.clone())
                .or_else(|| self.default_init.clone())
                .unwrap_or_default(),
        });
        self.persist_state();

        Ok(next_profile)
    }

    pub fn track(&mut self, payload: EventPayload) -> Result<(), ATrackError> {
        self.load_state();
        if payload.event.is_empty() {
            return Err(ATrackError::EventRequired);
        }

        let uuid = payload
            .uuid
            .clone()
            .or_else(|| self.get_uuid())
            .unwrap_or_else(create_uuid);

        if self.state.as_ref().map(|state| state.uuid.as_str()) != Some(uuid.as_str()) {
            self.upsert_init(UserUpsertPayload {
                uuid: Some(uuid.clone()),
                ..Default::default()
            })?;
        }

        let body = serde_json::json!({
            "sdkVersion": SDK_VERSION,
            "uuid": uuid,
            "event": payload.event,
            "attributes": payload.attributes.unwrap_or_default(),
            "timestamp": payload.timestamp.unwrap_or_else(now_iso),
            "context": merge_context(
                self.state.as_ref().map(|state| &state.context),
                payload.context.as_ref(),
            ),
        });

        self.transport.send(&self.event_endpoint, &body)
    }

    pub fn reset(&mut self) {
        self.state = None;
        self.storage.remove(&self.storage_key);
    }

    pub fn get_uuid(&self) -> Option<String> {
        self.state.as_ref().map(|state| state.uuid.clone())
    }

    pub fn get_user(&self) -> Option<UserProfile> {
        self.state.as_ref().map(|state| state.profile.clone())
    }

    pub fn get_profile(&self) -> Option<UserProfile> {
        self.state.as_ref().map(|state| state.profile.clone())
    }

    fn upsert_init(&mut self, input: UserUpsertPayload) -> Result<CreateUserResult, ATrackError> {
        self.load_state();

        let previous = self.state.clone();
        let uuid = input
            .uuid
            .clone()
            .or_else(|| previous.as_ref().map(|state| state.uuid.clone()))
            .unwrap_or_else(create_uuid);
        let mode = input.mode.unwrap_or_else(|| "merge".to_string());
        let next_context = merge_context(
            previous.as_ref().map(|state| &state.context),
            input
                .context
                .as_ref()
                .or(self.default_init.as_ref()),
        );
        let next_attributes = merge_attributes(
            previous.as_ref().map(|state| &state.profile.attributes),
            input.attributes.as_ref(),
            mode == "replace",
        );
        let timestamp = now_iso();

        let profile = UserProfile {
            uuid: uuid.clone(),
            attributes: next_attributes.clone(),
            created_at: previous
                .as_ref()
                .map(|state| state.profile.created_at.clone())
                .unwrap_or_else(|| timestamp.clone()),
            updated_at: timestamp,
        };

        let is_new_user = previous
            .as_ref()
            .map(|state| state.uuid != uuid)
            .unwrap_or(true);

        let body = serde_json::json!({
            "sdkVersion": SDK_VERSION,
            "uuid": uuid,
            "isNewUser": is_new_user,
            "mode": mode,
            "context": next_context,
            "attributes": next_attributes,
            "profile": profile,
        });
        self.transport.send(&self.init_endpoint, &body)?;

        let result = CreateUserResult {
            uuid: uuid.clone(),
            is_new_user,
            profile: profile.clone(),
        };

        self.state = Some(PersistedState {
            uuid,
            profile,
            context: next_context,
        });
        self.persist_state();

        Ok(result)
    }

    fn load_state(&mut self) {
        if self.state.is_some() {
            return;
        }

        let Some(raw) = self.storage.get(&self.storage_key) else {
            return;
        };

        match serde_json::from_str::<PersistedState>(&raw) {
            Ok(state) => self.state = Some(state),
            Err(_) => self.storage.remove(&self.storage_key),
        }
    }

    fn persist_state(&self) {
        let Some(state) = &self.state else {
            return;
        };

        if let Ok(raw) = serde_json::to_string(state) {
            self.storage.set(&self.storage_key, raw);
        }
    }
}

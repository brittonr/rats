use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WriteGeneration(u64);
impl WriteGeneration {
    pub const fn get(self) -> u64 {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeSource {
    Local(WriteGeneration),
    External,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistenceEffect {
    Save {
        generation: WriteGeneration,
        payload: String,
    },
    Flush,
    None,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistenceMessage {
    LoadRequested(String),
    ExternalChanged(String),
    SaveCompleted(WriteGeneration),
    SaveFailed(WriteGeneration),
    FlushCompleted,
    FlushFailed,
    DuplicateIgnored,
    LocalEchoSuppressed(WriteGeneration),
    SubscriptionInactive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceBridge {
    accepted_payload: Option<String>,
    next_generation: u64,
    pending: BTreeSet<WriteGeneration>,
    subscription_active: bool,
}
impl PersistenceBridge {
    pub const fn new() -> Self {
        Self {
            accepted_payload: None,
            next_generation: 1,
            pending: BTreeSet::new(),
            subscription_active: true,
        }
    }
    pub fn accept_loaded(&mut self, payload: String) {
        self.accepted_payload = Some(payload);
    }
    pub fn request_save(&mut self, payload: String) -> PersistenceEffect {
        if self.accepted_payload.as_deref() == Some(payload.as_str()) {
            return PersistenceEffect::None;
        }
        let generation = WriteGeneration(self.next_generation);
        self.next_generation = self.next_generation.saturating_add(1);
        self.pending.insert(generation);
        PersistenceEffect::Save {
            generation,
            payload,
        }
    }
    pub fn storage_change(&mut self, source: ChangeSource, payload: String) -> PersistenceMessage {
        if !self.subscription_active {
            return PersistenceMessage::SubscriptionInactive;
        }
        if let ChangeSource::Local(generation) = source
            && self.pending.remove(&generation)
        {
            self.accepted_payload = Some(payload);
            return PersistenceMessage::LocalEchoSuppressed(generation);
        }
        if self.accepted_payload.as_deref() == Some(payload.as_str()) {
            return PersistenceMessage::DuplicateIgnored;
        }
        PersistenceMessage::ExternalChanged(payload)
    }
    pub fn save_result(
        &mut self,
        generation: WriteGeneration,
        succeeded: bool,
    ) -> PersistenceMessage {
        self.pending.remove(&generation);
        if succeeded {
            PersistenceMessage::SaveCompleted(generation)
        } else {
            PersistenceMessage::SaveFailed(generation)
        }
    }
    pub fn drop_subscription(&mut self) {
        self.subscription_active = false;
    }
    pub const fn request_flush(&self) -> PersistenceEffect {
        PersistenceEffect::Flush
    }
}
impl Default for PersistenceBridge {
    fn default() -> Self {
        Self::new()
    }
}

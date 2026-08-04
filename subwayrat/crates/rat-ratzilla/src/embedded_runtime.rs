#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MountGeneration(u64);

impl MountGeneration {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeHostFacts {
    pub exists: bool,
    pub attached: bool,
    pub nonzero_size: bool,
    pub dom_backend: bool,
    pub fixture_supported: bool,
    pub backend_ready: bool,
}

pub fn validate_runtime_host(facts: RuntimeHostFacts) -> Result<(), EmbeddedRuntimeDiagnostic> {
    if !facts.exists {
        return Err(EmbeddedRuntimeDiagnostic::MissingHost);
    }
    if !facts.attached {
        return Err(EmbeddedRuntimeDiagnostic::DetachedHost);
    }
    if !facts.nonzero_size {
        return Err(EmbeddedRuntimeDiagnostic::ZeroSizedHost);
    }
    if !facts.dom_backend {
        return Err(EmbeddedRuntimeDiagnostic::UnsupportedBackend);
    }
    if !facts.fixture_supported {
        return Err(EmbeddedRuntimeDiagnostic::UnsupportedFixture);
    }
    if !facts.backend_ready {
        return Err(EmbeddedRuntimeDiagnostic::BackendFailure);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedRuntimeStatus {
    PreflightAccepted,
    Mounting,
    Mounted,
    Rejected,
    Failed,
    Unmounting,
    Unmounted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedRuntimeDiagnostic {
    PreflightRejected,
    MissingHost,
    DetachedHost,
    ZeroSizedHost,
    StaleGeneration,
    DuplicateMount,
    UnsupportedFixture,
    UnsupportedBackend,
    BackendFailure,
    PostUnmountCallback,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmbeddedRuntimeState {
    pub generation: MountGeneration,
    pub status: EmbeddedRuntimeStatus,
    pub mount_key: Option<String>,
    pub fixture_id: Option<String>,
    pub diagnostic: Option<EmbeddedRuntimeDiagnostic>,
    pub cleanup_count: u64,
    pub callback_count: u64,
}

impl Default for EmbeddedRuntimeState {
    fn default() -> Self {
        Self {
            generation: MountGeneration::new(0),
            status: EmbeddedRuntimeStatus::Unmounted,
            mount_key: None,
            fixture_id: None,
            diagnostic: None,
            cleanup_count: 0,
            callback_count: 0,
        }
    }
}

impl EmbeddedRuntimeState {
    pub fn begin_mount(
        &mut self,
        preflight_accepted: bool,
        generation: MountGeneration,
        mount_key: &str,
        fixture_id: &str,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        if !preflight_accepted {
            return Err(EmbeddedRuntimeDiagnostic::PreflightRejected);
        }
        if generation <= self.generation {
            return Err(EmbeddedRuntimeDiagnostic::StaleGeneration);
        }
        if matches!(
            self.status,
            EmbeddedRuntimeStatus::Mounting | EmbeddedRuntimeStatus::Mounted
        ) {
            return Err(EmbeddedRuntimeDiagnostic::DuplicateMount);
        }
        self.generation = generation;
        self.status = EmbeddedRuntimeStatus::Mounting;
        self.mount_key = Some(mount_key.to_string());
        self.fixture_id = Some(fixture_id.to_string());
        self.diagnostic = None;
        Ok(())
    }

    pub fn mounted(
        &mut self,
        generation: MountGeneration,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        self.require_current(generation)?;
        if self.status != EmbeddedRuntimeStatus::Mounting {
            return Err(EmbeddedRuntimeDiagnostic::BackendFailure);
        }
        self.status = EmbeddedRuntimeStatus::Mounted;
        Ok(())
    }

    pub fn fail_mount(
        &mut self,
        generation: MountGeneration,
        diagnostic: EmbeddedRuntimeDiagnostic,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        self.require_current(generation)?;
        if self.status != EmbeddedRuntimeStatus::Mounting {
            return Err(EmbeddedRuntimeDiagnostic::DuplicateMount);
        }
        self.status = EmbeddedRuntimeStatus::Failed;
        self.diagnostic = Some(diagnostic);
        self.mount_key = None;
        self.fixture_id = None;
        Ok(())
    }

    pub fn unmount(
        &mut self,
        generation: MountGeneration,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        if self.status == EmbeddedRuntimeStatus::Unmounted {
            return Ok(());
        }
        self.require_current(generation)?;
        self.status = EmbeddedRuntimeStatus::Unmounting;
        self.mount_key = None;
        self.fixture_id = None;
        self.status = EmbeddedRuntimeStatus::Unmounted;
        self.cleanup_count = self.cleanup_count.saturating_add(1);
        Ok(())
    }

    pub fn callback(
        &mut self,
        generation: MountGeneration,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        self.require_current(generation)?;
        if self.status != EmbeddedRuntimeStatus::Mounted {
            return Err(EmbeddedRuntimeDiagnostic::PostUnmountCallback);
        }
        self.callback_count = self.callback_count.saturating_add(1);
        Ok(())
    }

    fn require_current(
        &self,
        generation: MountGeneration,
    ) -> Result<(), EmbeddedRuntimeDiagnostic> {
        if generation != self.generation {
            return Err(EmbeddedRuntimeDiagnostic::StaleGeneration);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_host_validation_rejects_missing_detached_zero_unsupported_and_backend_failure() {
        let accepted = RuntimeHostFacts {
            exists: true,
            attached: true,
            nonzero_size: true,
            dom_backend: true,
            fixture_supported: true,
            backend_ready: true,
        };
        assert_eq!(validate_runtime_host(accepted), Ok(()));
        let cases = [
            (
                RuntimeHostFacts {
                    exists: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::MissingHost,
            ),
            (
                RuntimeHostFacts {
                    attached: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::DetachedHost,
            ),
            (
                RuntimeHostFacts {
                    nonzero_size: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::ZeroSizedHost,
            ),
            (
                RuntimeHostFacts {
                    dom_backend: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::UnsupportedBackend,
            ),
            (
                RuntimeHostFacts {
                    fixture_supported: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::UnsupportedFixture,
            ),
            (
                RuntimeHostFacts {
                    backend_ready: false,
                    ..accepted
                },
                EmbeddedRuntimeDiagnostic::BackendFailure,
            ),
        ];
        for (facts, diagnostic) in cases {
            assert_eq!(validate_runtime_host(facts), Err(diagnostic));
        }
    }

    #[test]
    fn preflight_acceptance_and_runtime_mount_are_distinct() {
        let mut state = EmbeddedRuntimeState::default();
        assert_eq!(state.status, EmbeddedRuntimeStatus::Unmounted);
        state
            .begin_mount(true, MountGeneration::new(1), "host::dom", "chrome.shell")
            .unwrap();
        assert_eq!(state.status, EmbeddedRuntimeStatus::Mounting);
        state.mounted(MountGeneration::new(1)).unwrap();
        assert_eq!(state.status, EmbeddedRuntimeStatus::Mounted);
    }

    #[test]
    fn stale_duplicate_and_rejected_mount_preserve_prior_mount_atomically() {
        let mut state = EmbeddedRuntimeState::default();
        state
            .begin_mount(true, MountGeneration::new(2), "host::dom", "chrome.shell")
            .unwrap();
        state.mounted(MountGeneration::new(2)).unwrap();
        let accepted = state.clone();
        assert_eq!(
            state.begin_mount(true, MountGeneration::new(3), "host::dom", "dialog.basic"),
            Err(EmbeddedRuntimeDiagnostic::DuplicateMount)
        );
        assert_eq!(state, accepted);
        assert_eq!(
            state.begin_mount(true, MountGeneration::new(1), "other::dom", "dialog.basic"),
            Err(EmbeddedRuntimeDiagnostic::StaleGeneration)
        );
        assert_eq!(state, accepted);
        assert_eq!(
            state.begin_mount(false, MountGeneration::new(3), "other::dom", "dialog.basic"),
            Err(EmbeddedRuntimeDiagnostic::PreflightRejected)
        );
        assert_eq!(state, accepted);
    }

    #[test]
    fn backend_failure_is_non_mounted_and_cleanup_is_idempotent() {
        let mut state = EmbeddedRuntimeState::default();
        state
            .begin_mount(true, MountGeneration::new(1), "host::dom", "chrome.shell")
            .unwrap();
        state
            .fail_mount(
                MountGeneration::new(1),
                EmbeddedRuntimeDiagnostic::BackendFailure,
            )
            .unwrap();
        assert_eq!(state.status, EmbeddedRuntimeStatus::Failed);
        assert_eq!(
            state.diagnostic,
            Some(EmbeddedRuntimeDiagnostic::BackendFailure)
        );
        state.unmount(MountGeneration::new(1)).unwrap();
        let cleaned = state.clone();
        state.unmount(MountGeneration::new(1)).unwrap();
        assert_eq!(state, cleaned);
    }

    #[test]
    fn stale_and_post_unmount_callbacks_do_not_mutate_state() {
        let mut state = EmbeddedRuntimeState::default();
        state
            .begin_mount(true, MountGeneration::new(4), "host::dom", "chrome.shell")
            .unwrap();
        state.mounted(MountGeneration::new(4)).unwrap();
        assert_eq!(
            state.callback(MountGeneration::new(3)),
            Err(EmbeddedRuntimeDiagnostic::StaleGeneration)
        );
        state.unmount(MountGeneration::new(4)).unwrap();
        let cleaned = state.clone();
        assert_eq!(
            state.callback(MountGeneration::new(4)),
            Err(EmbeddedRuntimeDiagnostic::PostUnmountCallback)
        );
        assert_eq!(state, cleaned);
    }
}

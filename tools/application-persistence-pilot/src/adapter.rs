use amethystate::{DefaultStore, StoreBuilder, amethystate};
use std::path::Path;

#[amethystate(prefix = "rats_showcase_pilot", mode = "persistent")]
pub struct StoredPilotSnapshot {
    #[amestate(default = String::new())]
    pub snapshot: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreErrorCode {
    OpenFailed,
    MigrationFailed,
    SchemaDrift,
    LoadFailed,
    SaveFailed,
    FlushFailed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreDiagnostic {
    pub code: StoreErrorCode,
    pub subject: &'static str,
}

pub struct NativePersistenceAdapter {
    _store: DefaultStore,
    state: StoredPilotSnapshot,
}
impl NativePersistenceAdapter {
    pub fn open(path: &Path) -> Result<Self, StoreDiagnostic> {
        let store_result = StoreBuilder::new(path).debounce(25).build_with_report();
        let (store, report): (DefaultStore, _) =
            operation_result(store_result, StoreErrorCode::OpenFailed, "native-store")?;
        if report.has_failures() {
            return Err(diagnostic(StoreErrorCode::MigrationFailed, "migration"));
        }
        if report.has_drift() {
            return Err(diagnostic(StoreErrorCode::SchemaDrift, "schema"));
        }
        let state = operation_result(
            StoredPilotSnapshot::load_with(&store),
            StoreErrorCode::LoadFailed,
            "snapshot",
        )?;
        Ok(Self {
            _store: store,
            state,
        })
    }
    pub fn load(&self) -> Option<&str> {
        (!self.state.snapshot.is_empty()).then_some(self.state.snapshot.as_str())
    }
    pub fn save(&mut self, payload: &str) -> Result<(), StoreDiagnostic> {
        operation_result(
            self.state
                .mutate(|data| data.snapshot = payload.to_string()),
            StoreErrorCode::SaveFailed,
            "snapshot",
        )
    }
    pub fn save_lazy(&mut self, payload: &str) -> Result<(), StoreDiagnostic> {
        operation_result(
            self.state
                .mutate_lazy(|data| data.snapshot = payload.to_string()),
            StoreErrorCode::SaveFailed,
            "snapshot",
        )
    }
    pub fn flush(&self) -> Result<(), StoreDiagnostic> {
        operation_result(self.state.save(), StoreErrorCode::FlushFailed, "snapshot")
    }
    pub fn close(self) -> Result<(), StoreDiagnostic> {
        self.flush()
    }
}
fn operation_result<T, E>(
    result: Result<T, E>,
    code: StoreErrorCode,
    subject: &'static str,
) -> Result<T, StoreDiagnostic> {
    result.map_err(|_| diagnostic(code, subject))
}
const fn diagnostic(code: StoreErrorCode, subject: &'static str) -> StoreDiagnostic {
    StoreDiagnostic { code, subject }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_flush_failures_have_distinct_content_free_diagnostics() {
        let write = operation_result(Err::<(), _>(()), StoreErrorCode::SaveFailed, "snapshot")
            .expect_err("write");
        let flush = operation_result(Err::<(), _>(()), StoreErrorCode::FlushFailed, "snapshot")
            .expect_err("flush");
        assert_eq!(write.code, StoreErrorCode::SaveFailed);
        assert_eq!(flush.code, StoreErrorCode::FlushFailed);
        assert_eq!(write.subject, "snapshot");
        assert_eq!(flush.subject, "snapshot");
    }
}

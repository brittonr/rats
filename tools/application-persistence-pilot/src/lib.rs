pub mod adapter;
pub mod bridge;
pub mod model;

#[cfg(test)]
mod tests {
    use super::adapter::{NativePersistenceAdapter, StoreErrorCode};
    use super::bridge::{ChangeSource, PersistenceBridge, PersistenceEffect, PersistenceMessage};
    use super::model::{
        ExternalCanonicalSnapshot, ExternalPreference, LiveApplicationState, LiveWorkspace,
        PersistenceCode, ThemeChoice, decode_to_live, encode_live, reject_external_snapshot,
    };

    fn live() -> LiveApplicationState {
        LiveApplicationState {
            session_id: "session.old".into(),
            theme: ThemeChoice::Dark,
            reduced_motion: true,
            workspaces: vec![LiveWorkspace {
                durable_id: "workspace.main".into(),
                live_id: "live.old".into(),
                name: "Main".into(),
            }],
            external_preference: Some(ExternalPreference {
                stable_external_ref: "view.editor".into(),
                wrap_lines: true,
            }),
            focused_part: Some("terminal.secret".into()),
            renderer_cache_entries: 44,
            diagnostic_count: 9,
            process_handle_present: true,
        }
    }

    #[test]
    fn round_trip_regenerates_live_state_and_excludes_transient_fields() {
        let encoded = encode_live(&live()).expect("encode");
        assert!(!encoded.contains("session.old"));
        assert!(!encoded.contains("live.old"));
        assert!(!encoded.contains("terminal.secret"));
        let restored =
            decode_to_live(&encoded, "session.new", Some("view.editor"), true).expect("restore");
        assert_eq!(restored.session_id, "session.new");
        assert_eq!(restored.workspaces[0].live_id, "session.new.workspace.0");
        assert_eq!(restored.focused_part, None);
        assert!(!restored.process_handle_present);
        assert_eq!(restored.renderer_cache_entries, 0);
    }

    #[test]
    fn version_one_migrates_only_when_the_step_is_enabled() {
        let v1 = r#"{"version":1,"theme":"light","workspace_names":["One","Two"]}"#;
        let migrated = decode_to_live(v1, "restart", None, true).expect("migration");
        assert_eq!(migrated.theme, ThemeChoice::Light);
        assert_eq!(migrated.workspaces[1].durable_id, "workspace.1");
        assert_eq!(
            decode_to_live(v1, "restart", None, false)
                .expect_err("missing step")
                .code,
            PersistenceCode::MissingMigration
        );
    }

    #[test]
    fn corrupt_future_drift_duplicate_and_stale_data_fail_atomically() {
        assert_eq!(
            decode_to_live("not-json", "s", None, true)
                .expect_err("corrupt")
                .code,
            PersistenceCode::Corrupt
        );
        assert_eq!(
            decode_to_live(r#"{"version":99}"#, "s", None, true)
                .expect_err("future")
                .code,
            PersistenceCode::FutureVersion
        );
        let unknown = r#"{"version":2,"theme":"dark","reduced_motion":false,"workspaces":[],"external_preference":null,"drift":true}"#;
        assert_eq!(
            decode_to_live(unknown, "s", None, true)
                .expect_err("drift")
                .code,
            PersistenceCode::Corrupt
        );
        let duplicate = r#"{"version":2,"theme":"dark","reduced_motion":false,"workspaces":[{"durable_id":"same","name":"One"},{"durable_id":"same","name":"Two"}],"external_preference":null}"#;
        assert_eq!(
            decode_to_live(duplicate, "s", None, true)
                .expect_err("duplicate")
                .code,
            PersistenceCode::DuplicateId
        );
        let encoded = encode_live(&live()).expect("encode");
        assert_eq!(
            decode_to_live(&encoded, "s", Some("view.other"), true)
                .expect_err("stale")
                .code,
            PersistenceCode::StaleExternalReference
        );
    }

    #[test]
    fn canonical_downstream_snapshot_is_never_a_durable_dto() {
        let external = ExternalCanonicalSnapshot {
            resource_id: "resource.1".into(),
            revision: 7,
            process_id: Some(42),
            authorization: true,
        };
        assert_eq!(
            reject_external_snapshot(&external).code,
            PersistenceCode::ExternalAuthority
        );
    }

    #[test]
    fn message_bridge_suppresses_echoes_duplicates_and_out_of_band_mutation() {
        let mut bridge = PersistenceBridge::new();
        bridge.accept_loaded("old".into());
        let effect = bridge.request_save("new".into());
        let (generation, payload) = match effect {
            PersistenceEffect::Save {
                generation,
                payload,
            } => (generation, payload),
            other => panic!("unexpected {other:?}"),
        };
        assert_eq!(
            bridge.storage_change(ChangeSource::Local(generation), payload),
            PersistenceMessage::LocalEchoSuppressed(generation)
        );
        assert_eq!(
            bridge.storage_change(ChangeSource::External, "new".into()),
            PersistenceMessage::DuplicateIgnored
        );
        assert_eq!(
            bridge.storage_change(ChangeSource::External, "outside".into()),
            PersistenceMessage::ExternalChanged("outside".into())
        );
        assert_eq!(bridge.request_save("new".into()), PersistenceEffect::None);
    }

    #[test]
    fn rapid_updates_receive_ordered_generations_without_clock_input() {
        let mut bridge = PersistenceBridge::new();
        let mut previous = 0;
        for index in 0..32 {
            let PersistenceEffect::Save { generation, .. } =
                bridge.request_save(format!("value-{index}"))
            else {
                unreachable!("new values request writes");
            };
            assert!(generation.get() > previous);
            previous = generation.get();
            assert_eq!(
                bridge.save_result(generation, true),
                PersistenceMessage::SaveCompleted(generation)
            );
        }
    }

    #[test]
    fn dropped_subscription_and_restart_are_explicit() {
        let mut bridge = PersistenceBridge::new();
        bridge.drop_subscription();
        assert_eq!(
            bridge.storage_change(ChangeSource::External, "outside".into()),
            PersistenceMessage::SubscriptionInactive
        );
        let restarted = PersistenceBridge::new();
        assert_eq!(restarted.request_flush(), PersistenceEffect::Flush);
    }

    #[test]
    fn reviewed_dioxus_adapter_compiles_only_in_the_native_private_harness() {
        let backend = std::any::TypeId::of::<amethystate_dioxus::DioxusBackend>();
        assert_eq!(
            backend,
            std::any::TypeId::of::<amethystate_dioxus::DioxusBackend>()
        );
    }

    #[test]
    fn native_amethystate_store_round_trips_and_flushes_on_close() {
        let directory = tempfile::tempdir().expect("temporary store");
        let path = directory.path().join("pilot.redb");
        let encoded = encode_live(&live()).expect("encode");
        let mut adapter = NativePersistenceAdapter::open(&path).expect("open");
        assert_eq!(adapter.load(), None);
        adapter.save_lazy(&encoded).expect("lazy save");
        adapter.close().expect("flush close");
        let adapter = NativePersistenceAdapter::open(&path).expect("reopen");
        assert_eq!(adapter.load(), Some(encoded.as_str()));
    }

    #[test]
    fn invalid_store_location_returns_content_free_open_failure() {
        let directory = tempfile::tempdir().expect("temporary store");
        let file = directory.path().join("file");
        std::fs::write(&file, b"occupied").expect("seed file");
        let error = NativePersistenceAdapter::open(&file.join("child"))
            .err()
            .expect("open failure");
        assert_eq!(error.code, StoreErrorCode::OpenFailed);
        assert_eq!(error.subject, "native-store");
    }
}

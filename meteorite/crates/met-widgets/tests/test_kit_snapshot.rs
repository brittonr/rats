use rat_test_kit::Snapshot;
use rat_test_kit::SnapshotRole;

#[test]
fn meteorite_owns_its_deterministic_projection_adapter() {
    let fixture = [("component", "counter"), ("value", "1"), ("focused", "true")];
    let lines = fixture.into_iter().map(|(key, value)| format!("{key}={value}")).collect();
    let snapshot = Snapshot::try_new("meteorite.counter", SnapshotRole::MeteoriteProjection, lines)
        .expect("bounded Meteorite projection");
    assert_eq!(snapshot.role, SnapshotRole::MeteoriteProjection);
    assert_eq!(snapshot.lines().len(), 3);
}

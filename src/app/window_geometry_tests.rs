use super::super::window_sizing::{launch_size, LaunchInput, TimerCounts};
use super::*;
use crate::persistence::SettingsRepository;
use rusqlite::Connection;

fn in_memory_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn sample_geometry() -> WindowGeometry {
    WindowGeometry::new((640.0, 480.0), (10.0, 20.0)).unwrap()
}

#[test]
fn codec_round_trip_preserves_fields_and_canonical_layout() {
    let geometry = WindowGeometry::new((640.5, 480.25), (-120.0, 80.0)).unwrap();
    assert_eq!(geometry.encode(), "v1,640.5,480.25,-120,80");
    assert_eq!(
        WindowGeometry::decode("v1,640.5,480.25,-120,80"),
        Some(geometry)
    );
    assert_eq!(geometry.inner_size(), (640.5, 480.25));
    assert_eq!(geometry.outer_position(), (-120.0, 80.0));
}

#[test]
fn decode_rejects_invalid_records_completely() {
    assert_eq!(WindowGeometry::decode("v2,640,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,480,-120"), None);
    assert_eq!(WindowGeometry::decode("v1,640,480,-120,80,0"), None);
    assert_eq!(WindowGeometry::decode("v1,x,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,y,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,480,*,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,480,-120,*"), None);
    assert_eq!(WindowGeometry::decode("v1,NaN,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,NaN,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,inf,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,-inf,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,0,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,-640,480,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,0,-120,80"), None);
    assert_eq!(WindowGeometry::decode("v1,640,-480,-120,80"), None);
    assert_eq!(WindowGeometry::new((0.0, 100.0), (0.0, 0.0)), None);
}

#[test]
fn decode_accepts_negative_positions() {
    let geometry = WindowGeometry::decode("v1,100,100,-120,-80").unwrap();
    assert_eq!(geometry.outer_position(), (-120.0, -80.0));
}

#[test]
fn store_round_trip_save_reconstruct_restore() {
    let mut store = WindowGeometryStore::new(in_memory_settings()).unwrap();
    assert!(store.restored().is_none());
    let geometry = sample_geometry();
    store.save(geometry).unwrap();
    assert_eq!(
        store.repository.get(GEOMETRY_KEY).unwrap(),
        Some(geometry.encode())
    );
    let reconstructed = WindowGeometryStore::new(store.repository).unwrap();
    assert_eq!(reconstructed.restored(), Some(geometry));
}

#[test]
fn second_save_replaces_the_single_setting() {
    let mut store = WindowGeometryStore::new(in_memory_settings()).unwrap();
    store.save(sample_geometry()).unwrap();
    let replacement = WindowGeometry::new((800.0, 600.0), (-30.0, -40.0)).unwrap();
    store.save(replacement).unwrap();
    assert_eq!(
        store.repository.get(GEOMETRY_KEY).unwrap(),
        Some(replacement.encode())
    );
    let reconstructed = WindowGeometryStore::new(store.repository).unwrap();
    assert_eq!(reconstructed.restored(), Some(replacement));
}

#[test]
fn store_reads_are_cached_after_construction() {
    let geometry = sample_geometry();
    let mut settings = in_memory_settings();
    settings.set(GEOMETRY_KEY, &geometry.encode()).unwrap();
    let mut store = WindowGeometryStore::new(settings).unwrap();
    store.repository.set(GEOMETRY_KEY, "v1,10,10,0,0").unwrap();
    assert_eq!(store.restored(), Some(geometry));
}

#[test]
fn invalid_stored_record_uses_vertical_launch_fallback() {
    let mut settings = in_memory_settings();
    settings.set(GEOMETRY_KEY, "v1,NaN,480,-120,80").unwrap();
    let store = WindowGeometryStore::new(settings).unwrap();
    let input = LaunchInput {
        restored_inner_size: store.restored().map(|geometry| geometry.inner_size()),
        counts: TimerCounts {
            active: 0,
            stopped: 0,
        },
    };
    assert_eq!(store.restored(), None);
    assert_eq!(launch_size(input), (560.0, 320.0));
}

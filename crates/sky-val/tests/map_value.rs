mod common;

use common::sample_values;
use sky_val::{SkyMap, SkyValue, keyno, map};

#[test]
fn all_value_variants_round_trip() {
    let samples = sample_values();
    let mut value = map(());
    for (i, sample) in samples.iter().enumerate() {
        value = value.insert(keyno(i as u32), sample.clone());
    }
    for (i, sample) in samples.iter().enumerate() {
        assert_eq!(value.query(keyno(i as u32)), *sample);
        assert!(value.contains(keyno(i as u32)));
    }
}

#[test]
fn all_key_variants_round_trip_and_stay_distinct() {
    let samples = sample_values();
    let mut value = map(());
    for (i, sample) in samples.iter().enumerate() {
        value = value.insert(sample.clone(), keyno(i as u32));
    }
    // Distinctness: every sample key survived as its own entry.
    assert_eq!(value.query_all().len(), samples.len());
    for (i, sample) in samples.iter().enumerate() {
        assert_eq!(value.query(sample.clone()), keyno(i as u32));
        assert!(value.contains(sample.clone()));
    }
    assert!(!value.contains(keyno(u32::MAX)));
}

#[test]
fn overwrite_preserves_original_for_all_key_variants() {
    let samples = sample_values();
    for (i, key) in samples.iter().enumerate() {
        let sibling = samples[(i + 1) % samples.len()].clone();
        let base = map(())
            .insert(key.clone(), keyno(10))
            .insert(sibling.clone(), keyno(20));
        let out = base.insert(key.clone(), keyno(99));
        assert_eq!(base.query(key.clone()), keyno(10)); // original unchanged
        assert_eq!(base.query(sibling.clone()), keyno(20));
        assert_eq!(out.query(key.clone()), keyno(99));
        assert_eq!(out.query(sibling.clone()), keyno(20));
    }
}

#[test]
fn map_constructs_from_unit_and_sky_map() {
    assert_eq!(map(()), SkyValue::Map(SkyMap::new()));
    let populated = SkyMap::new().insert(keyno(1), keyno(2));
    assert_eq!(
        map(populated),
        SkyValue::Map(SkyMap::new().insert(keyno(1), keyno(2)))
    );
}

#[test]
fn from_unit_creates_empty_sky_map() {
    assert_eq!(SkyMap::from(()), SkyMap::new());
}

#[test]
fn map_is_empty() {
    let value = map(());
    assert!(value.query_all().is_empty());
    assert!(!value.contains(keyno(1)));
}

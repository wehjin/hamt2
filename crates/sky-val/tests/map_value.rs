mod common;

use common::sample_values;
use sky_val::{SkyValue, empty_map};

#[test]
fn all_value_variants_round_trip() {
    let samples = sample_values();
    let mut value = empty_map();
    for (i, sample) in samples.iter().enumerate() {
        value = value.insert(i as u32, sample.clone());
    }
    for (i, sample) in samples.iter().enumerate() {
        assert_eq!(value.query(i as u32), *sample);
        assert!(value.contains(i as u32));
    }
}

#[test]
fn all_key_variants_round_trip_and_stay_distinct() {
    let samples = sample_values();
    let mut value = empty_map();
    for (i, sample) in samples.iter().enumerate() {
        value = value.insert(sample.clone(), i as u32);
    }
    // Distinctness: every sample key survived as its own entry.
    assert_eq!(value.query_all().len(), samples.len());
    for (i, sample) in samples.iter().enumerate() {
        assert_eq!(value.query(sample.clone()), SkyValue::U32(i as u32));
        assert!(value.contains(sample.clone()));
    }
    assert!(!value.contains(SkyValue::U32(u32::MAX)));
}

#[test]
fn overwrite_preserves_original_for_all_key_variants() {
    let samples = sample_values();
    for (i, key) in samples.iter().enumerate() {
        let sibling = samples[(i + 1) % samples.len()].clone();
        let base = empty_map()
            .insert(key.clone(), 10u32)
            .insert(sibling.clone(), 20u32);
        let out = base.insert(key.clone(), 99u32);
        assert_eq!(base.query(key.clone()), SkyValue::U32(10)); // original unchanged
        assert_eq!(base.query(sibling.clone()), SkyValue::U32(20));
        assert_eq!(out.query(key.clone()), SkyValue::U32(99));
        assert_eq!(out.query(sibling.clone()), SkyValue::U32(20));
    }
}

mod common;

use common::sample_values;
use sky_val::{SkyMap, SkyValue, keyno, map, nil};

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
fn map_is_empty() {
    let value = map(());
    assert!(value.query_all().is_empty());
    assert!(!value.contains(keyno(1)));
}

#[test]
fn query_passes_through_map() {
    let value = map(()).insert(keyno(7), keyno(42));
    assert_eq!(value.query(keyno(7)), keyno(42));
    assert_eq!(value.query(keyno(8)), nil());
}

#[test]
fn query_deep_passes_through_map() {
    let value = map(()).insert_deep([1, 2, 3].map(keyno), keyno(42));
    assert_eq!(value.query_deep([1, 2, 3].map(keyno)), keyno(42));
    assert_eq!(
        value.query_deep([1, 2].map(keyno)),
        map(()).insert(keyno(3), keyno(42))
    );
    assert_eq!(value.query_deep([1, 9].map(keyno)), nil());
}

#[test]
fn query_all_returns_all_entries() {
    let mut got = map(())
        .insert(keyno(1), keyno(10))
        .insert(keyno(2), keyno(20))
        .query_all();
    got.sort_by_key(|(k, _)| k.clone());
    assert_eq!(got, vec![(keyno(1), keyno(10)), (keyno(2), keyno(20))]);
}

#[test]
fn contains_passes_through_map() {
    let value = map(())
        .insert(keyno(7), keyno(42))
        .insert(keyno(8), nil());
    assert!(value.contains(keyno(7)));
    assert!(value.contains(keyno(8)));
    assert!(!value.contains(keyno(9)));
}

#[test]
fn insert_on_map_passes_through_and_preserves_original() {
    let base = map(()).insert(keyno(1), keyno(10));
    let out = base.insert(keyno(2), keyno(20));
    assert_eq!(base.query(keyno(2)), nil());
    assert_eq!(out.query(keyno(1)), keyno(10));
    assert_eq!(out.query(keyno(2)), keyno(20));
}

#[test]
fn insert_deep_on_map_passes_through_and_preserves_original() {
    let base = map(()).insert_deep([1, 2].map(keyno), keyno(10));
    let out = base.insert_deep([1, 3].map(keyno), keyno(20));
    assert_eq!(base.query_deep([1, 3].map(keyno)), nil());
    assert_eq!(out.query_deep([1, 2].map(keyno)), keyno(10));
    assert_eq!(out.query_deep([1, 3].map(keyno)), keyno(20));
}

#[test]
fn nil_and_absent_keys_return_nil() {
    let value = map(()).insert(keyno(7), nil());
    assert_eq!(value.query(keyno(7)), nil());
    assert_eq!(value.query(keyno(8)), nil());
}

use sky_val::{SkyValue, bool, empty_map};

#[test]
fn bool_values_round_trip() {
    let value = empty_map().insert(7, true).insert(8, false);
    assert_eq!(value.query(7), bool(true));
    assert_eq!(value.query(8), bool(false));
}

#[test]
fn bool_keys_round_trip() {
    let value = empty_map().insert(true, 10u32).insert(false, 11u32);
    assert_eq!(value.query(true), SkyValue::U32(10));
    assert_eq!(value.query(false), SkyValue::U32(11));
    assert!(value.contains(true));
    assert!(value.contains(false));
    assert!(!value.contains(9u32));
}

#[test]
fn bool_keys_are_distinct_from_u32_keys() {
    let value = empty_map()
        .insert(true, 10u32)
        .insert(false, 11u32)
        .insert(1u32, 12u32)
        .insert(0u32, 13u32);
    assert_eq!(value.query(true), SkyValue::U32(10));
    assert_eq!(value.query(false), SkyValue::U32(11));
    assert_eq!(value.query(1u32), SkyValue::U32(12));
    assert_eq!(value.query(0u32), SkyValue::U32(13));
}

#[test]
fn bool_key_overwrite_preserves_original() {
    let base = empty_map().insert(true, 10u32);
    let out = base.insert(true, 99u32);
    assert_eq!(base.query(true), SkyValue::U32(10)); // original unchanged
    assert_eq!(out.query(true), SkyValue::U32(99));
    assert_eq!(out.query(false), SkyValue::Nil);
}

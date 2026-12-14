use sky_val::{SkyValue, bool, empty_map, int};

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

#[test]
fn int_values_round_trip() {
    let value = empty_map()
        .insert(7, int(42))
        .insert(8, int(0))
        .insert(9, int(-1))
        .insert(10, int(i64::MIN))
        .insert(11, int(i64::MAX));
    assert_eq!(value.query(7), int(42));
    assert_eq!(value.query(8), int(0));
    assert_eq!(value.query(9), int(-1));
    assert_eq!(value.query(10), int(i64::MIN));
    assert_eq!(value.query(11), int(i64::MAX));
}

#[test]
fn int_keys_round_trip() {
    let value = empty_map()
        .insert(int(42), 10u32)
        .insert(int(-1), 11u32)
        .insert(int(0), 12u32);
    assert_eq!(value.query(int(42)), SkyValue::U32(10));
    assert_eq!(value.query(int(-1)), SkyValue::U32(11));
    assert_eq!(value.query(int(0)), SkyValue::U32(12));
    assert!(value.contains(int(42)));
    assert!(value.contains(int(-1)));
    assert!(!value.contains(int(43)));
}

#[test]
fn int_keys_are_distinct_from_u32_keys() {
    let value = empty_map()
        .insert(int(0), 10u32)
        .insert(int(1), 11u32)
        .insert(int(42), 12u32)
        .insert(0u32, 13u32)
        .insert(1u32, 14u32)
        .insert(42u32, 15u32);
    assert_eq!(value.query(int(0)), SkyValue::U32(10));
    assert_eq!(value.query(int(1)), SkyValue::U32(11));
    assert_eq!(value.query(int(42)), SkyValue::U32(12));
    assert_eq!(value.query(0u32), SkyValue::U32(13));
    assert_eq!(value.query(1u32), SkyValue::U32(14));
    assert_eq!(value.query(42u32), SkyValue::U32(15));
}

#[test]
fn int_key_overwrite_preserves_original() {
    let base = empty_map().insert(int(42), 10u32);
    let out = base.insert(int(42), 99u32);
    assert_eq!(base.query(int(42)), SkyValue::U32(10)); // original unchanged
    assert_eq!(out.query(int(42)), SkyValue::U32(99));
    assert_eq!(out.query(int(43)), SkyValue::Nil);
}

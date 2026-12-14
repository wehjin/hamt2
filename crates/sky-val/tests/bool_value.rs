use sky_val::{SkyValue, bool};

#[test]
fn bool_constructs_both_variants() {
    assert_eq!(bool(true), SkyValue::Bool(true));
    assert_eq!(bool(false), SkyValue::Bool(false));
}

#[test]
fn as_bool_returns_the_bool() {
    assert_eq!(bool(true).as_bool(), Some(true));
    assert_eq!(bool(false).as_bool(), Some(false));
    assert_eq!(SkyValue::U32(1).as_bool(), None);
    assert_eq!(SkyValue::Nil.as_bool(), None);
}

#[test]
fn from_bool_converts() {
    let value: SkyValue = true.into();
    assert_eq!(value, bool(true));
    let value: SkyValue = false.into();
    assert_eq!(value, bool(false));
}

#[test]
fn query_on_bool_returns_nil() {
    assert_eq!(bool(true).query(0), SkyValue::Nil);
    assert_eq!(bool(false).query(0), SkyValue::Nil);
}

#[test]
fn query_deep_on_bool_returns_nil() {
    assert_eq!(bool(true).query_deep([1, 2]), SkyValue::Nil);
    assert_eq!(bool(false).query_deep([1, 2]), SkyValue::Nil);
}

#[test]
fn contains_on_bool_is_false() {
    assert!(!bool(true).contains(0));
    assert!(!bool(false).contains(0));
}

#[test]
#[should_panic(expected = "leaf")]
fn query_all_on_bool_panics() {
    let _ = bool(true).query_all();
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_on_bool_panics() {
    let _ = bool(true).insert(1, 1u32);
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_deep_on_bool_panics() {
    let _ = bool(false).insert_deep([1, 2], 1u32);
}

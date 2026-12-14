use sky_val::{SkyValue, bool, int};

#[test]
fn int_constructs_the_variant() {
    assert_eq!(int(42), SkyValue::Integer(42));
    assert_eq!(int(0), SkyValue::Integer(0));
    assert_eq!(int(-1), SkyValue::Integer(-1));
    assert_eq!(int(i64::MIN), SkyValue::Integer(i64::MIN));
    assert_eq!(int(i64::MAX), SkyValue::Integer(i64::MAX));
}

#[test]
fn as_int_returns_the_i64() {
    assert_eq!(int(42).as_int(), Some(42));
    assert_eq!(int(-1).as_int(), Some(-1));
    assert_eq!(SkyValue::U32(1).as_int(), None);
    assert_eq!(bool(true).as_int(), None);
    assert_eq!(SkyValue::Nil.as_int(), None);
}

#[test]
fn query_on_int_returns_nil() {
    assert_eq!(int(42).query(0), SkyValue::Nil);
    assert_eq!(int(-1).query(0), SkyValue::Nil);
}

#[test]
fn query_deep_on_int_returns_nil() {
    assert_eq!(int(42).query_deep([1, 2]), SkyValue::Nil);
    assert_eq!(int(-1).query_deep([1, 2]), SkyValue::Nil);
}

#[test]
fn contains_on_int_is_false() {
    assert!(!int(42).contains(0));
    assert!(!int(-1).contains(0));
}

#[test]
#[should_panic(expected = "leaf")]
fn query_all_on_int_panics() {
    let _ = int(42).query_all();
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_on_int_panics() {
    let _ = int(42).insert(1, 1u32);
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_deep_on_int_panics() {
    let _ = int(-1).insert_deep([1, 2], 1u32);
}

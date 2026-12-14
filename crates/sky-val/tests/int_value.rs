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

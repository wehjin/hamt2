mod common;

use common::sample_values;
use sky_val::{SkyValue, int, keyno};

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
    for sample in sample_values() {
        assert_eq!(
            sample.as_int().is_some(),
            matches!(sample, SkyValue::Integer(_))
        );
    }
}

#[test]
fn from_i64_converts() {
    let value: SkyValue = 42i64.into();
    assert_eq!(value, int(42));
    let value: SkyValue = (-1i64).into();
    assert_eq!(value, int(-1));
    let value: SkyValue = i64::MIN.into();
    assert_eq!(value, int(i64::MIN));
    let value: SkyValue = i64::MAX.into();
    assert_eq!(value, int(i64::MAX));
    // An integer is distinct from a keyno with the same numeric value.
    assert_ne!(int(42), keyno(42));
}

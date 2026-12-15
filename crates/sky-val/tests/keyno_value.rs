mod common;

use common::sample_values;
use sky_val::{SkyValue, int, keyno};

#[test]
fn keyno_constructs_the_variant() {
    assert_eq!(keyno(0), SkyValue::Keyno(0));
    assert_eq!(keyno(42), SkyValue::Keyno(42));
    assert_eq!(keyno(u32::MAX), SkyValue::Keyno(u32::MAX));
}

#[test]
fn as_keyno_returns_the_u32() {
    assert_eq!(keyno(42).as_keyno(), Some(42));
    assert_eq!(keyno(0).as_keyno(), Some(0));
    assert_eq!(keyno(u32::MAX).as_keyno(), Some(u32::MAX));
    for sample in sample_values() {
        assert_eq!(
            sample.as_keyno().is_some(),
            matches!(sample, SkyValue::Keyno(_))
        );
    }
}

#[test]
fn from_u32_converts() {
    let value: SkyValue = 0u32.into();
    assert_eq!(value, keyno(0));
    let value: SkyValue = 42u32.into();
    assert_eq!(value, keyno(42));
    let value: SkyValue = u32::MAX.into();
    assert_eq!(value, keyno(u32::MAX));
    // A keyno is distinct from an integer with the same numeric value.
    assert_ne!(keyno(42), int(42));
}

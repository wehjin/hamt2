mod common;

use common::sample_values;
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
    for sample in sample_values() {
        assert_eq!(sample.as_bool().is_some(), matches!(sample, SkyValue::Bool(_)));
    }
}

#[test]
fn from_bool_converts() {
    let value: SkyValue = true.into();
    assert_eq!(value, bool(true));
    let value: SkyValue = false.into();
    assert_eq!(value, bool(false));
}

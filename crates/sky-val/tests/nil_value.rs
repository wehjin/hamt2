mod common;

use common::sample_values;
use sky_val::{SkyValue, keyno, nil};

#[test]
fn nil_constructs_the_variant() {
    assert_eq!(nil(), SkyValue::Nil);
}

#[test]
fn is_nil_identifies_nil() {
    assert!(nil().is_nil());
    for sample in sample_values() {
        assert_eq!(sample.is_nil(), sample == nil());
    }
}

#[test]
fn query_all_on_nil_is_empty() {
    assert_eq!(nil().query_all(), Vec::new());
}

#[test]
fn insert_on_nil_promotes_to_map() {
    let value = nil().insert(keyno(7), keyno(42));
    assert_eq!(value.query(keyno(7)), keyno(42));
}

#[test]
fn insert_deep_on_nil_promotes_to_map() {
    let value = nil().insert_deep([1, 2, 3].map(keyno), keyno(42));
    assert_eq!(value.query_deep([1, 2, 3].map(keyno)), keyno(42));
}

#[test]
fn nil_behaves_as_empty_map() {
    assert_eq!(nil().query(keyno(1)), nil());
    assert_eq!(nil().query_deep([1, 2].map(keyno)), nil());
    assert!(!nil().contains(keyno(1)));
    let value = nil().insert(keyno(1), keyno(1));
    assert_eq!(value.query(keyno(1)), keyno(1));
}

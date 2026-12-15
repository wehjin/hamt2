mod common;

use common::sample_values;
use sky_val::{SkyValue, bytes, keyword, string};

#[test]
fn string_constructs_the_variant() {
    assert_eq!(string(""), SkyValue::String(String::new()));
    assert_eq!(string("hello"), SkyValue::String("hello".into()));
    assert_eq!(
        string(String::from("owned")),
        SkyValue::String(String::from("owned"))
    );
    assert_eq!(string("héllo"), SkyValue::String("héllo".into()));
    // A string is distinct from bytes or a keyword with the same text.
    assert_ne!(string("owned"), bytes(b"owned"));
    assert_ne!(string("owned"), keyword("owned"));
}

#[test]
fn as_str_returns_the_str() {
    assert_eq!(string("hello").as_str(), Some("hello"));
    assert_eq!(string("").as_str(), Some(""));
    for sample in sample_values() {
        assert_eq!(
            sample.as_str().is_some(),
            matches!(sample, SkyValue::String(_))
        );
    }
}

mod common;

use common::sample_values;
use sky_val::{SkyBytes, SkyValue, bytes, string};

#[test]
fn bytes_constructs_the_variant() {
    assert_eq!(bytes(b""), bytes(Vec::new()));
    assert_eq!(
        bytes(b"hello"),
        bytes(b"hello".as_slice()),
        "array and slice inputs agree"
    );
    let owned = vec![b'h', b'e', b'l', b'l', b'o'];
    assert_eq!(bytes(b"hello"), bytes(&owned));
    assert_eq!(bytes(b"hello"), bytes(owned));
    assert_eq!(
        bytes([4u8, 5]),
        bytes(vec![4u8, 5]),
        "array and vec inputs agree"
    );
    assert_eq!(
        bytes(SkyBytes::from(vec![7u8, 8])),
        bytes(vec![7u8, 8]),
        "SkyBytes input passes through"
    );
    // Byte sequences are distinct from strings with the same text.
    assert_ne!(bytes(b"owned"), string("owned"));
}

#[test]
fn as_bytes_returns_the_slice() {
    assert_eq!(bytes(b"hello").as_bytes(), Some(b"hello".as_slice()));
    assert_eq!(bytes(b"").as_bytes(), Some(b"".as_slice()));
    for sample in sample_values() {
        assert_eq!(
            sample.as_bytes().is_some(),
            matches!(sample, SkyValue::Bytes(_))
        );
    }
}

#[test]
fn bytes_is_distinct_from_other_variants() {
    let value = bytes(b"sample");
    assert!(matches!(value, SkyValue::Bytes(_)));
    for sample in sample_values() {
        if !matches!(sample, SkyValue::Bytes(_)) {
            assert_ne!(value, sample);
        }
    }
}

use sky_val::{SkyBytes, SkyValue, bool, bytes, int, keyno, keyword, nil, string};

#[test]
fn bytes_constructs_the_variant() {
    assert_eq!(bytes(b""), bytes(Vec::new()));
    assert_eq!(
        bytes(b"hello"),
        bytes(b"hello".as_slice()),
        "array and slice inputs agree"
    );
    assert_eq!(bytes(b"hello"), bytes(&vec![b'h', b'e', b'l', b'l', b'o']));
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
    assert_eq!(string("hello").as_bytes(), None);
    assert_eq!(keyword("hello").as_bytes(), None);
    assert_eq!(keyno(1).as_bytes(), None);
    assert_eq!(int(1).as_bytes(), None);
    assert_eq!(bool(true).as_bytes(), None);
    assert_eq!(nil().as_bytes(), None);
}

#[test]
fn bytes_is_distinct_from_other_variants() {
    let value = bytes(b"hello");
    assert!(matches!(value, SkyValue::Bytes(_)));
    assert_ne!(value, string("hello"));
    assert_ne!(value, keyword("hello"));
    assert_ne!(value, keyno(1));
    assert_ne!(value, int(1));
    assert_ne!(value, bool(true));
    assert_ne!(value, nil());
}

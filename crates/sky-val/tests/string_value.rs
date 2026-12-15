use sky_val::{SkyValue, bytes, keyno, keyword, nil, string};

#[test]
fn string_constructs_the_variant() {
    assert_eq!(string(""), SkyValue::String(String::new()));
    assert_eq!(string("hello"), SkyValue::String("hello".into()));
    assert_eq!(
        string(String::from("owned")),
        SkyValue::String(String::from("owned"))
    );
    assert_eq!(string("héllo"), SkyValue::String("héllo".into()));
}

#[test]
fn as_str_returns_the_str() {
    assert_eq!(string("hello").as_str(), Some("hello"));
    assert_eq!(string("").as_str(), Some(""));
    assert_eq!(keyword("hello").as_str(), None);
    assert_eq!(bytes(b"hello").as_str(), None);
    assert_eq!(keyno(1).as_str(), None);
    assert_eq!(nil().as_str(), None);
}

#[test]
fn from_string_types_convert() {
    let value: SkyValue = "borrowed".into();
    assert_eq!(value, string("borrowed"));
    let owned = String::from("owned");
    let value: SkyValue = (&owned).into();
    assert_eq!(value, string("owned"));
    let value: SkyValue = owned.clone().into();
    assert_eq!(value, string("owned"));
    // Strings no longer convert to Bytes.
    assert_ne!(value, bytes(b"owned"));
}

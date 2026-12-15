use sky_val::{SkyBytes, SkyValue, bytes, string};

#[test]
fn bytes_constructs_the_variant() {
    assert_eq!(bytes(b""), SkyValue::Bytes(SkyBytes::from(b"".as_slice())));
    assert_eq!(
        bytes(b"hello"),
        SkyValue::Bytes(SkyBytes::from(b"hello".as_slice()))
    );
    assert_eq!(
        bytes(vec![1u8, 2, 3]),
        SkyValue::Bytes(SkyBytes::from(vec![1u8, 2, 3]))
    );
    assert_eq!(
        bytes([4u8, 5]),
        SkyValue::Bytes(SkyBytes::from([4u8, 5]))
    );
}

#[test]
fn as_bytes_returns_the_slice() {
    assert_eq!(bytes(b"hello").as_bytes(), Some(b"hello".as_slice()));
    assert_eq!(bytes(b"").as_bytes(), Some(b"".as_slice()));
    assert_eq!(string("hello").as_bytes(), None);
    assert_eq!(SkyValue::U32(1).as_bytes(), None);
    assert_eq!(SkyValue::Nil.as_bytes(), None);
}

#[test]
fn from_byte_types_convert() {
    let value: SkyValue = b"borrowed".as_slice().into();
    assert_eq!(value, bytes(b"borrowed"));
    let value: SkyValue = [1u8, 2].into();
    assert_eq!(value, bytes([1u8, 2]));
    let value: SkyValue = (&vec![3u8, 4]).into();
    assert_eq!(value, bytes([3u8, 4]));
    let value: SkyValue = vec![5u8, 6].into();
    assert_eq!(value, bytes([5u8, 6]));
    let value: SkyValue = SkyBytes::from(vec![7u8, 8]).into();
    assert_eq!(value, bytes([7u8, 8]));
    // Byte sequences no longer convert to String.
    assert_ne!(bytes(b"owned"), string("owned"));
}

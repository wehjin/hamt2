use sky_val::{SkyValue, bool, keyno, nil};

#[test]
fn bool_constructs_both_variants() {
    assert_eq!(bool(true), SkyValue::Bool(true));
    assert_eq!(bool(false), SkyValue::Bool(false));
}

#[test]
fn as_bool_returns_the_bool() {
    assert_eq!(bool(true).as_bool(), Some(true));
    assert_eq!(bool(false).as_bool(), Some(false));
    assert_eq!(keyno(1).as_bool(), None);
    assert_eq!(nil().as_bool(), None);
}

#[test]
fn from_bool_converts() {
    let value: SkyValue = true.into();
    assert_eq!(value, bool(true));
    let value: SkyValue = false.into();
    assert_eq!(value, bool(false));
}

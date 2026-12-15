use crate::{SkyMap, keyno};

#[test]
fn query_value_exists_works() {
    let m = SkyMap::new().insert(keyno(32), keyno(33));
    let v = m.get(keyno(32));
    assert_eq!(v, Some(&keyno(33)));
}

#[test]
fn deep_insert_and_query_works() {
    let m = SkyMap::new().insert_deep([1u32, 2, 3], keyno(45));
    let v = m.get_in([1u32, 2, 3]);
    assert_eq!(v, Some(&keyno(45)));
}

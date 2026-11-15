use sky_val::{SkyMap, SkyValue};

#[test]
fn list_keys_works() {
    let trie = SkyMap::new().insert(33, 33).insert(34, 34);

    let mut keys = trie.list_keys();
    keys.sort();
    assert_eq!(keys, vec![SkyValue::U32(33), SkyValue::U32(34)])
}

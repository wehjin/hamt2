use sky_val::{SkyMap, TrieValue};

#[test]
fn list_keys_works() {
    let trie = SkyMap::new().insert(33, 33).insert(34, 34);

    let mut keys = trie.list_keys();
    keys.sort();
    assert_eq!(keys, vec![TrieValue::U32(33), TrieValue::U32(34)])
}

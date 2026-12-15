use sky_val::{SkyMap, keyno};

#[test]
fn list_keys_works() {
    let trie = SkyMap::new().insert(keyno(33), keyno(33)).insert(keyno(34), keyno(34));

    let mut keys = trie.list_keys();
    keys.sort();
    assert_eq!(keys, vec![keyno(33), keyno(34)])
}

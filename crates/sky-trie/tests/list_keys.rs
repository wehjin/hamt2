use sky_trie::{SkyTrie, TrieValue};

#[test]
fn list_keys_works() {
    let trie = SkyTrie::new().insert(33, 33).insert(34, 34);

    let mut keys = trie.list_keys();
    keys.sort();
    assert_eq!(keys, vec![TrieValue::U32(33), TrieValue::U32(34)])
}

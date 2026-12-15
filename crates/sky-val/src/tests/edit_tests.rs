use crate::{SkyMap, keyno};

#[test]
fn new_trie_is_empty() {
    let trie = SkyMap::new();
    assert_eq!(trie.query_all(), vec![]);
}

#[test]
fn insert_then_query() {
    let insert_value = keyno(34);
    let trie = SkyMap::new().insert(keyno(33), insert_value.clone());
    let query_value = trie.get(keyno(33)).unwrap();
    assert_eq!(query_value, &insert_value);
}

#[test]
fn multiple_inserts_accumulate() {
    let trie = SkyMap::new()
        .insert(keyno(20), keyno(21))
        .insert(keyno(30), keyno(31));
    let mut values = trie.query_all();
    values.sort_by(|(a, _), (b, _)| a.cmp(b));
    assert_eq!(
        values,
        vec![(keyno(20), keyno(21)), (keyno(30), keyno(31))]
    );
}

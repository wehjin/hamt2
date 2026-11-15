use crate::{SkyMap, SkyValue};

#[test]
fn new_trie_is_empty() {
    let trie = SkyMap::new();
    assert_eq!(trie.query_all(), vec![]);
}

#[test]
fn insert_then_query() {
    let insert_value = SkyValue::U32(34);
    let trie = SkyMap::new().insert(33, insert_value.clone());
    let query_value = trie.get(33).unwrap();
    assert_eq!(query_value, &insert_value);
}

#[test]
fn multiple_inserts_accumulate() {
    let trie = SkyMap::new()
        .insert(20, 21)
        .insert(30, 31);
    let mut values = trie.query_all();
    values.sort_by(|(a, _), (b, _)| a.cmp(b));
    assert_eq!(
        values,
        vec![(SkyValue::U32(20), SkyValue::U32(21)), (SkyValue::U32(30), SkyValue::U32(31))]
    );
}

use crate::{SkyMap, SkyValue, int};

mod edit;
mod edit_tests;
mod mem_insert;

#[test]
fn insert_does_not_affect_original() {
    let trie = SkyMap::new();
    let next = trie.insert(7, 7);
    assert_eq!(trie.get(7), None);
    assert_eq!(next.get(7), Some(&SkyValue::U32(7)));
}

#[test]
fn bool_key_remove_round_trips() {
    let trie = SkyMap::new().insert(true, 10u32);
    let (next, removed) = trie.remove(true);
    assert_eq!(removed, Some(SkyValue::U32(10)));
    assert_eq!(next.get(true), None);
    assert_eq!(trie.get(true), Some(&SkyValue::U32(10))); // original unchanged
}

#[test]
fn int_key_remove_round_trips() {
    let trie = SkyMap::new().insert(int(42), 10u32);
    let (next, removed) = trie.remove(int(42));
    assert_eq!(removed, Some(SkyValue::U32(10)));
    assert_eq!(next.get(int(42)), None);
    assert_eq!(trie.get(int(42)), Some(&SkyValue::U32(10))); // original unchanged
}

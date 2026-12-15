use crate::{SkyMap, SkyValue, keyno};

mod edit;
mod edit_tests;
mod insertion_order;
mod iterator;
mod list_keys;
mod mem_insert;
mod remove;

#[test]
fn insert_does_not_affect_original() {
    let trie = SkyMap::new();
    let next = trie.insert(keyno(7), keyno(7));
    assert_eq!(trie.get(keyno(7)), None);
    assert_eq!(next.get(keyno(7)), Some(&keyno(7)));
}

#[test]
fn insert_returns_new_trie() {
    let trie = SkyMap::new();
    let next = trie.insert(keyno(7), keyno(7));
    assert_eq!(trie.get(keyno(7)), None);
    assert_eq!(next.get(keyno(7)), Some(&keyno(7)));
}

#[test]
fn insert_deep_returns_new_trie() {
    let trie = SkyMap::new();
    let next = trie.insert_deep([1, 2, 3].map(keyno), keyno(42));
    assert_eq!(trie.get_in([1, 2, 3].map(keyno)), None);
    assert_eq!(next.get_in([1, 2, 3].map(keyno)), Some(&keyno(42)));
}

#[test]
fn from_unit_creates_empty_sky_map() {
    assert_eq!(SkyMap::from(()), SkyMap::new());
}

#[test]
fn query_deep_returns_trie() {
    let trie = SkyMap::new().insert_deep([1, 2, 3].map(keyno), keyno(42));
    let sub = match trie.get_in([1, 2].map(keyno)) {
        Some(SkyValue::Map(t)) => t,
        _ => panic!("expected trie"),
    };
    assert_eq!(sub.get(keyno(3)), Some(&keyno(42)));
    assert_eq!(trie.get_in([1, 9].map(keyno)), None);
}

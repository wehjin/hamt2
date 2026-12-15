use crate::{SkyMap, keyno};

mod edit;
mod edit_tests;
mod mem_insert;

#[test]
fn insert_does_not_affect_original() {
    let trie = SkyMap::new();
    let next = trie.insert(keyno(7), keyno(7));
    assert_eq!(trie.get(keyno(7)), None);
    assert_eq!(next.get(keyno(7)), Some(&keyno(7)));
}

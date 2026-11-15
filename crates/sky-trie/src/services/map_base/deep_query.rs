use crate::services::map_base;
use crate::{HashKey, MapBase, TrieValue};

pub fn query_value_deep(root: MapBase, key: &[TrieValue]) -> Option<TrieValue> {
    assert!(!key.is_empty(), "empty deep path");
    let mut current_map_base = root;
    let last_index = key.len() - 1;
    for (i, k) in key.iter().enumerate() {
        match map_base::query_value(current_map_base, HashKey::new(k.clone())) {
            None => {
                return None;
            }
            Some(value) => {
                if i < last_index {
                    let TrieValue::Trie(sky_trie) = value else {
                        // A non-trie value has no sub-trie below it.
                        return None;
                    };
                    current_map_base = sky_trie.root;
                } else {
                    return Some(value);
                }
            }
        }
    }
    unreachable!();
}

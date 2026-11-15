use sky_trie::{SkyTrie, TrieValue};
use std::cmp::Ordering;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Structural hash of a value via a fixed-seed `DefaultHasher`.
fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn flat_keys_are_insertion_order_independent() {
    let mut forward = SkyTrie::new();
    let mut reverse = SkyTrie::new();
    for key in 0u32..=200 {
        forward = forward.insert(key, key);
    }
    for key in (0u32..=200).rev() {
        reverse = reverse.insert(key, key);
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn deep_paths_are_insertion_order_independent() {
    let mut forward = SkyTrie::new();
    let mut reverse = SkyTrie::new();
    for key in 0u32..=40 {
        forward = forward.insert_deep([0, key], key);
    }
    for key in (0u32..=40).rev() {
        reverse = reverse.insert_deep([0, key], key);
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn mixed_key_kinds_are_insertion_order_independent() {
    let u32_key = TrieValue::U32(1);
    let bytes_key = TrieValue::Bytes(b"two".to_vec());
    let nil_key = TrieValue::Nil;
    let trie_key = TrieValue::trie().insert(9, 9u32);

    let forward = SkyTrie::new()
        .insert(u32_key.clone(), 1u32)
        .insert(bytes_key.clone(), 2u32)
        .insert(nil_key.clone(), 3u32)
        .insert(trie_key.clone(), 4u32);
    let reverse = SkyTrie::new()
        .insert(trie_key.clone(), 4u32)
        .insert(nil_key.clone(), 3u32)
        .insert(bytes_key.clone(), 2u32)
        .insert(u32_key.clone(), 1u32);

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn differing_histories_converge_to_same_value() {
    let a = SkyTrie::new().insert(1, 1u32).insert(2, 2u32).insert(1, 3u32);
    let b = SkyTrie::new().insert(2, 2u32).insert(1, 3u32);

    assert_eq!(a, b);
    assert_eq!(hash_of(&a), hash_of(&b));
}

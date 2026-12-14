mod common;

use common::sample_values;
use sky_val::{SkyMap, SkyValue};
use std::cmp::Ordering;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Structural hash of a value via a fixed-seed `DefaultHasher`.
fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn remove_returns_removed_value_and_new_trie() {
    let trie = SkyMap::new().insert(7, 7u32);
    let (next, removed) = trie.remove(7);
    assert_eq!(removed, Some(SkyValue::U32(7)));
    assert_eq!(trie.get(7), Some(&SkyValue::U32(7))); // original unchanged
    assert_eq!(next.get(7), None);
}

#[test]
fn remove_absent_key_is_a_noop() {
    let trie = SkyMap::new().insert(1, 1u32);
    let (next, removed) = trie.remove(2);
    assert_eq!(removed, None);
    assert_eq!(next, trie);
}

#[test]
fn remove_last_key_empties_trie() {
    let trie = SkyMap::new().insert(1, 1u32);
    let (next, removed) = trie.remove(1);
    assert_eq!(removed, Some(SkyValue::U32(1)));
    assert!(next.query_all().is_empty());
    assert_eq!(next, SkyMap::new());
}

#[test]
fn remove_nil_value_still_removes_key() {
    let trie = SkyMap::new().insert(8, SkyValue::Nil);
    assert_eq!(trie.get(8), Some(&SkyValue::Nil));
    let (next, removed) = trie.remove(8);
    assert_eq!(removed, Some(SkyValue::Nil));
    assert_eq!(next.get(8), None);
}

#[test]
fn remove_some_keys_leaves_the_rest() {
    let mut trie = SkyMap::new();
    for key in 0u32..=32 {
        trie = trie.insert(key, key);
    }

    let removed_keys = [0u32, 7, 16, 32];
    for key in removed_keys {
        let (next, removed) = trie.remove(key);
        assert_eq!(removed, Some(SkyValue::U32(key)));
        trie = next;
    }

    for key in 0u32..=32 {
        if removed_keys.contains(&key) {
            assert_eq!(trie.get(key), None);
        } else {
            assert_eq!(trie.get(key), Some(&SkyValue::U32(key)));
        }
    }
}

#[test]
fn remove_each_key_matches_freshly_built_map() {
    let keys = (0u32..=40).collect::<Vec<_>>();
    let full = {
        let mut t = SkyMap::new();
        for &key in &keys {
            t = t.insert(key, key);
        }
        t
    };

    for i in 0..keys.len() {
        let (reduced, removed) = full.remove(keys[i]);
        assert_eq!(removed, Some(SkyValue::U32(keys[i])));

        let mut expected = SkyMap::new();
        for (j, &key) in keys.iter().enumerate() {
            if j != i {
                expected = expected.insert(key, key);
            }
        }
        assert_eq!(
            reduced, expected,
            "structure diverged after removing {}",
            keys[i]
        );
    }
}

#[test]
fn remove_then_insert_round_trips() {
    let trie = SkyMap::new()
        .insert(1, 1u32)
        .insert(2, 2u32)
        .insert(3, 3u32)
        .insert_deep([4, 5], 45u32);

    let (reduced, removed) = trie.remove(2);
    assert_eq!(removed, Some(SkyValue::U32(2)));
    let restored = reduced.insert(2, 2u32);
    assert_eq!(restored, trie);
}

#[test]
fn remove_preserves_hash_and_ordering() {
    let keys = (0u32..=40).collect::<Vec<_>>();
    let dropped = [7u32, 19, 31];

    let mut full = SkyMap::new();
    let mut expected = SkyMap::new();
    for &key in &keys {
        full = full.insert(key, key);
        if !dropped.contains(&key) {
            expected = expected.insert(key, key);
        }
    }

    let mut reduced = full;
    for key in dropped {
        let (next, removed) = reduced.remove(key);
        assert_eq!(removed, Some(SkyValue::U32(key)));
        reduced = next;
    }

    assert_eq!(reduced, expected);
    assert_eq!(hash_of(&reduced), hash_of(&expected));
    assert_eq!(reduced.cmp(&expected), Ordering::Equal);
}

#[test]
fn remove_is_order_independent() {
    let full = {
        let mut trie = SkyMap::new();
        for key in 0u32..=40 {
            trie = trie.insert(key, key);
        }
        trie
    };

    let dropped = [3u32, 11, 20, 33];

    let mut forward = full.clone();
    for key in dropped {
        let (next, _) = forward.remove(key);
        forward = next;
    }

    let mut reverse = full;
    for key in dropped.iter().rev().copied() {
        let (next, _) = reverse.remove(key);
        reverse = next;
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn remove_round_trips_for_all_key_variants() {
    let samples = sample_values();
    let mut full = SkyMap::new();
    for (i, key) in samples.iter().enumerate() {
        full = full.insert(key.clone(), i as u32);
    }

    for (i, key) in samples.iter().enumerate() {
        let (next, removed) = full.remove(key.clone());
        assert_eq!(removed, Some(SkyValue::U32(i as u32)));
        assert_eq!(next.get(key.clone()), None);
        assert_eq!(full.get(key.clone()), Some(&SkyValue::U32(i as u32))); // original unchanged
        let sibling_index = (i + 1) % samples.len();
        assert_eq!(
            next.get(samples[sibling_index].clone()),
            Some(&SkyValue::U32(sibling_index as u32))
        );
    }
}

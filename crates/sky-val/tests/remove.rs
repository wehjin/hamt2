mod common;

use common::sample_values;
use sky_val::{SkyMap, keyno, nil};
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
    let trie = SkyMap::new().insert(keyno(7), keyno(7));
    let (next, removed) = trie.remove(keyno(7));
    assert_eq!(removed, Some(keyno(7)));
    assert_eq!(trie.get(keyno(7)), Some(&keyno(7))); // original unchanged
    assert_eq!(next.get(keyno(7)), None);
}

#[test]
fn remove_absent_key_is_a_noop() {
    let trie = SkyMap::new().insert(keyno(1), keyno(1));
    let (next, removed) = trie.remove(keyno(2));
    assert_eq!(removed, None);
    assert_eq!(next, trie);
}

#[test]
fn remove_last_key_empties_trie() {
    let trie = SkyMap::new().insert(keyno(1), keyno(1));
    let (next, removed) = trie.remove(keyno(1));
    assert_eq!(removed, Some(keyno(1)));
    assert!(next.query_all().is_empty());
    assert_eq!(next, SkyMap::new());
}

#[test]
fn remove_nil_value_still_removes_key() {
    let trie = SkyMap::new().insert(keyno(8), nil());
    assert_eq!(trie.get(keyno(8)), Some(&nil()));
    let (next, removed) = trie.remove(keyno(8));
    assert_eq!(removed, Some(nil()));
    assert_eq!(next.get(keyno(8)), None);
}

#[test]
fn remove_some_keys_leaves_the_rest() {
    let mut trie = SkyMap::new();
    for key in 0u32..=32 {
        trie = trie.insert(keyno(key), keyno(key));
    }

    let removed_keys = [0u32, 7, 16, 32];
    for key in removed_keys {
        let (next, removed) = trie.remove(keyno(key));
        assert_eq!(removed, Some(keyno(key)));
        trie = next;
    }

    for key in 0u32..=32 {
        if removed_keys.contains(&key) {
            assert_eq!(trie.get(keyno(key)), None);
        } else {
            assert_eq!(trie.get(keyno(key)), Some(&keyno(key)));
        }
    }
}

#[test]
fn remove_each_key_matches_freshly_built_map() {
    let keys = (0u32..=40).collect::<Vec<_>>();
    let full = {
        let mut t = SkyMap::new();
        for &key in &keys {
            t = t.insert(keyno(key), keyno(key));
        }
        t
    };

    for i in 0..keys.len() {
        let (reduced, removed) = full.remove(keyno(keys[i]));
        assert_eq!(removed, Some(keyno(keys[i])));

        let mut expected = SkyMap::new();
        for (j, &key) in keys.iter().enumerate() {
            if j != i {
                expected = expected.insert(keyno(key), keyno(key));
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
        .insert(keyno(1), keyno(1))
        .insert(keyno(2), keyno(2))
        .insert(keyno(3), keyno(3))
        .insert_deep([4, 5].map(keyno), keyno(45));

    let (reduced, removed) = trie.remove(keyno(2));
    assert_eq!(removed, Some(keyno(2)));
    let restored = reduced.insert(keyno(2), keyno(2));
    assert_eq!(restored, trie);
}

#[test]
fn remove_preserves_hash_and_ordering() {
    let keys = (0u32..=40).collect::<Vec<_>>();
    let dropped = [7u32, 19, 31];

    let mut full = SkyMap::new();
    let mut expected = SkyMap::new();
    for &key in &keys {
        full = full.insert(keyno(key), keyno(key));
        if !dropped.contains(&key) {
            expected = expected.insert(keyno(key), keyno(key));
        }
    }

    let mut reduced = full;
    for key in dropped {
        let (next, removed) = reduced.remove(keyno(key));
        assert_eq!(removed, Some(keyno(key)));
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
            trie = trie.insert(keyno(key), keyno(key));
        }
        trie
    };

    let dropped = [3u32, 11, 20, 33];

    let mut forward = full.clone();
    for key in dropped {
        let (next, _) = forward.remove(keyno(key));
        forward = next;
    }

    let mut reverse = full;
    for key in dropped.iter().rev().copied() {
        let (next, _) = reverse.remove(keyno(key));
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
        full = full.insert(key.clone(), keyno(i as u32));
    }

    for (i, key) in samples.iter().enumerate() {
        let (next, removed) = full.remove(key.clone());
        assert_eq!(removed, Some(keyno(i as u32)));
        assert_eq!(next.get(key.clone()), None);
        assert_eq!(full.get(key.clone()), Some(&keyno(i as u32))); // original unchanged
        let sibling_index = (i + 1) % samples.len();
        assert_eq!(
            next.get(samples[sibling_index].clone()),
            Some(&keyno(sibling_index as u32))
        );
    }
}

use crate::{SkyMap, SkyValue, keyno};
use std::collections::HashMap;

#[test]
fn max_u32_value_insertions_works() {
    let trie = SkyMap::new().insert(keyno(100), keyno(u32::MAX));
    assert_eq!(
        trie.get(keyno(100)).and_then(SkyValue::as_keyno),
        Some(u32::MAX)
    );
}

#[test]
fn multiple_insertions_work() {
    let trie = SkyMap::new().insert(keyno(1), keyno(1));
    let values = trie
        .clone()
        .into_iter()
        .keynos()
        .collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values.get(&keyno(1)), Some(&1));
    let trie = trie.insert(keyno(2), keyno(2));
    assert_eq!(&keyno(1), trie.get(keyno(1)).unwrap());
    assert_eq!(&keyno(2), trie.get(keyno(2)).unwrap());
    let values = trie.into_iter().keynos().collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values.get(&keyno(1)), Some(&1));
    assert_eq!(values.get(&keyno(2)), Some(&2));
}

#[test]
fn snapshot_queries_work() {
    let trie = SkyMap::new()
        .insert(keyno(1), keyno(42))
        .insert_deep([2, 42].map(keyno), keyno(242));

    let snap = trie.clone();
    assert_eq!(Some(42), snap.get(keyno(1)).and_then(SkyValue::as_keyno));
    assert_eq!(Some(&keyno(242)), snap.get_in([2, 42].map(keyno)));
}

#[test]
fn multi_depth_saturation_in_multiple_edits_work() {
    // Insert values past root saturation.
    let mut trie = SkyMap::new().insert(keyno(100), keyno(42));
    for a in 0u32..=32 {
        trie = trie.insert_deep([3, a].map(keyno), keyno(a));
    }

    // Check insertions are present.
    assert_eq!(Some(42), trie.get(keyno(100)).and_then(SkyValue::as_keyno));
    for a in 0u32..=32 {
        assert_eq!(Some(&keyno(a)), trie.get_in([3, a].map(keyno)));
    }

    // Deep insert values past root-block saturation at multiple sub-trie depths.
    for i in 0u32..35 {
        let e = 5 + i;
        trie = trie.insert_deep([e, 0].map(keyno), keyno(e));
    }
    for i in 0u32..35 {
        let a = 3 + i;
        trie = trie.insert_deep([4, a].map(keyno), keyno(a));
    }
    for a in 32u32..=64 {
        trie = trie.insert_deep([3, a].map(keyno), keyno(a));
    }

    // Test post-commit insertions.
    for a in 0u32..=64 {
        assert_eq!(Some(&keyno(a)), trie.get_in([3, a].map(keyno)));
    }
}

#[test]
fn later_insertion_overwrites_earlier_insertion() {
    let trie = SkyMap::new().insert(keyno(1), keyno(42)).insert(keyno(1), keyno(43));
    assert_eq!(Some(43), trie.get(keyno(1)).and_then(SkyValue::as_keyno));
}

#[test]
fn different_keys_store_different_values() {
    // 33 keys will saturate the root block.
    let keys = (0u32..=32).collect::<Vec<_>>();
    let mut trie = SkyMap::new();
    for i in &keys {
        trie = trie.insert(keyno(*i), keyno(*i));
    }
    let values = trie.into_iter().keynos().collect::<HashMap<SkyValue, u32>>();
    let expected = keys
        .iter()
        .map(|key| (keyno(*key), *key))
        .collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values, expected);
}

#[test]
fn deep_insertions_work_basic() {
    let trie = SkyMap::new().insert_deep([2, 42].map(keyno), keyno(242));
    assert_eq!(Some(&keyno(242)), trie.get_in([2, 42].map(keyno)));
}

#[test]
fn deep_insertions_work_with_saturated_root() {
    let mut trie = SkyMap::new();
    for e in 0u32..=33 {
        trie = trie.insert_deep([e, e].map(keyno), keyno(e));
    }
    {
        let value = trie.get_in([keyno(4)]);
        let Some(SkyValue::Map(sky_trie)) = value else {
            panic!("expected trie");
        };
        assert_eq!(1, sky_trie.root.map.slot_count());
    }
    {
        let value = trie.get_in([4, 4].map(keyno));
        assert_eq!(Some(&keyno(4)), value);
    }
    {
        let value = trie.get_in([4, 1].map(keyno));
        assert_eq!(None, value);
    }
    {
        let value = trie.get_in([5, 2].map(keyno));
        assert_eq!(None, value);
    }
}

use crate::{SkyMap, SkyValue};
use std::collections::HashMap;

fn k(n: u32) -> SkyValue {
    SkyValue::U32(n)
}

#[test]
fn max_u32_value_insertions_works() {
    let trie = SkyMap::new().insert(100, u32::MAX);
    assert_eq!(trie.get(100).and_then(SkyValue::as_u32), Some(u32::MAX));
}

#[test]
fn multiple_insertions_work() {
    let trie = SkyMap::new().insert(1, 1);
    let values = trie
        .clone()
        .into_iter()
        .u32s()
        .collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values.get(&k(1)), Some(&1));
    let trie = trie.insert(2, 2);
    assert_eq!(&SkyValue::U32(1), trie.get(1).unwrap());
    assert_eq!(&SkyValue::U32(2), trie.get(2).unwrap());
    let values = trie.into_iter().u32s().collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values.get(&k(1)), Some(&1));
    assert_eq!(values.get(&k(2)), Some(&2));
}

#[test]
fn snapshot_queries_work() {
    let trie = SkyMap::new()
        .insert(1, 42)
        .insert_deep([2, 42], 242);

    let snap = trie.clone();
    assert_eq!(Some(42), snap.get(1).and_then(SkyValue::as_u32));
    assert_eq!(Some(&SkyValue::U32(242)), snap.get_in([2, 42]));
}

#[test]
fn multi_depth_saturation_in_multiple_edits_work() {
    // Insert values past root saturation.
    let mut trie = SkyMap::new().insert(100, 42);
    for a in 0u32..=32 {
        trie = trie.insert_deep([3, a], a);
    }

    // Check insertions are present.
    assert_eq!(Some(42), trie.get(100).and_then(SkyValue::as_u32));
    for a in 0u32..=32 {
        assert_eq!(Some(&SkyValue::U32(a)), trie.get_in([3, a]));
    }

    // Deep insert values past root-block saturation at multiple sub-trie depths.
    for i in 0u32..35 {
        let e = 5 + i;
        trie = trie.insert_deep([e, 0], e);
    }
    for i in 0u32..35 {
        let a = 3 + i;
        trie = trie.insert_deep([4, a], a);
    }
    for a in 32u32..=64 {
        trie = trie.insert_deep([3, a], a);
    }

    // Test post-commit insertions.
    for a in 0u32..=64 {
        assert_eq!(Some(&SkyValue::U32(a)), trie.get_in([3, a]));
    }
}

#[test]
fn later_insertion_overwrites_earlier_insertion() {
    let trie = SkyMap::new().insert(1, 42).insert(1, 43);
    assert_eq!(Some(43), trie.get(1).and_then(SkyValue::as_u32));
}

#[test]
fn different_keys_store_different_values() {
    // 33 keys will saturate the root block.
    let keys = (0u32..=32).collect::<Vec<_>>();
    let mut trie = SkyMap::new();
    for i in &keys {
        trie = trie.insert(*i, *i);
    }
    let values = trie.into_iter().u32s().collect::<HashMap<SkyValue, u32>>();
    let expected = keys
        .iter()
        .map(|key| (k(*key), *key))
        .collect::<HashMap<SkyValue, u32>>();
    assert_eq!(values, expected);
}

#[test]
fn deep_insertions_work_basic() {
    let trie = SkyMap::new().insert_deep([2, 42], 242);
    assert_eq!(Some(&SkyValue::U32(242)), trie.get_in([2, 42]));
}

#[test]
fn deep_insertions_work_with_saturated_root() {
    let mut trie = SkyMap::new();
    for e in 0u32..=33 {
        trie = trie.insert_deep([e, e], e);
    }
    {
        let value = trie.get_in([4]);
        let Some(SkyValue::Map(sky_trie)) = value else {
            panic!("expected trie");
        };
        assert_eq!(1, sky_trie.root.map.slot_count());
    }
    {
        let value = trie.get_in([4, 4]);
        assert_eq!(Some(&SkyValue::U32(4)), value);
    }
    {
        let value = trie.get_in([4, 1]);
        assert_eq!(None, value);
    }
    {
        let value = trie.get_in([5, 2]);
        assert_eq!(None, value);
    }
}

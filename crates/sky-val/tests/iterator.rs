use sky_val::{SkyMap, SkyValue, int};

#[test]
fn into_iter_yields_u32s() {
    let trie = SkyMap::new()
        .insert(1, 1)
        .insert(2, 2)
        .insert(5, true)
        .insert(6, int(42))
        .insert_deep([3, 4], 34);

    let mut u32s = trie.into_iter().u32s().collect::<Vec<_>>();
    u32s.sort_by_key(|(key, _)| key.clone());
    assert_eq!(vec![(SkyValue::U32(1), 1), (SkyValue::U32(2), 2)], u32s);
}

#[test]
fn into_iter_yields_tries() {
    let trie = SkyMap::new()
        .insert(1, 1)
        .insert(2, 2)
        .insert(6, false)
        .insert(7, int(-1))
        .insert_deep([3, 4], 34);

    let tries = trie.into_iter().tries().collect::<Vec<_>>();
    assert_eq!(1, tries.len());
    assert_eq!(SkyValue::U32(3), tries[0].0);
}

#[test]
fn into_iter_empty() {
    let trie = SkyMap::new();
    assert!(trie.into_iter().collect::<Vec<_>>().is_empty());
}

#[test]
fn into_iter_single() {
    let trie = SkyMap::new().insert(7, 7);
    assert_eq!(
        vec![(SkyValue::U32(7), SkyValue::U32(7))],
        trie.into_iter().collect::<Vec<_>>()
    );
}

#[test]
fn into_iter_many() {
    let mut trie = SkyMap::new();
    for key in 0u32..35 {
        trie = trie.insert(key, key);
    }

    let mut kvs = trie.into_iter().collect::<Vec<_>>();
    kvs.sort_by_key(|(key, _)| key.clone());
    let expected = (0u32..35)
        .map(|key| (SkyValue::U32(key), SkyValue::U32(key)))
        .collect::<Vec<_>>();
    assert_eq!(expected, kvs);
}

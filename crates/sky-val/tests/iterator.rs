mod common;

use common::sample_values;
use sky_val::{SkyMap, SkyValue, keyno};

#[test]
fn into_iter_yields_keynos() {
    let samples = sample_values();
    let mut trie = SkyMap::new();
    for (i, sample) in samples.iter().enumerate() {
        trie = trie.insert(keyno(i as u32), sample.clone());
    }
    trie = trie.insert_deep([100, 4].map(keyno), keyno(34));

    let mut keynos = trie.into_iter().keynos().collect::<Vec<_>>();
    keynos.sort_by_key(|(key, _)| key.clone());
    let expected: Vec<(SkyValue, u32)> = samples
        .iter()
        .enumerate()
        .filter_map(|(i, sample)| sample.as_keyno().map(|v| (keyno(i as u32), v)))
        .collect();
    assert_eq!(expected, keynos);
}

#[test]
fn into_iter_yields_tries() {
    let samples = sample_values();
    let mut trie = SkyMap::new();
    for (i, sample) in samples.iter().enumerate() {
        trie = trie.insert(keyno(i as u32), sample.clone());
    }
    trie = trie.insert_deep([100, 4].map(keyno), keyno(34));

    let tries = trie.clone().into_iter().tries().collect::<Vec<_>>();
    let map_samples = samples
        .iter()
        .filter(|sample| matches!(sample, SkyValue::Map(_)))
        .count();
    assert_eq!(map_samples + 1, tries.len());

    let sub = match trie.get(keyno(100)) {
        Some(SkyValue::Map(t)) => t,
        _ => panic!("expected a subtrie at key 100"),
    };
    assert_eq!(sub.get(keyno(4)), Some(&keyno(34)));
}

#[test]
fn into_iter_empty() {
    let trie = SkyMap::new();
    assert!(trie.into_iter().collect::<Vec<_>>().is_empty());
}

#[test]
fn into_iter_single() {
    let trie = SkyMap::new().insert(keyno(7), keyno(7));
    assert_eq!(
        vec![(keyno(7), keyno(7))],
        trie.into_iter().collect::<Vec<_>>()
    );
}

#[test]
fn into_iter_many() {
    let mut trie = SkyMap::new();
    for key in 0u32..35 {
        trie = trie.insert(keyno(key), keyno(key));
    }

    let mut kvs = trie.into_iter().collect::<Vec<_>>();
    kvs.sort_by_key(|(key, _)| key.clone());
    let expected = (0u32..35)
        .map(|key| (keyno(key), keyno(key)))
        .collect::<Vec<_>>();
    assert_eq!(expected, kvs);
}

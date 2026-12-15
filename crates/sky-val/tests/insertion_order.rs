mod common;

use common::sample_values;
use sky_val::{SkyMap, keyno};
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
    let mut forward = SkyMap::new();
    let mut reverse = SkyMap::new();
    for key in 0u32..=200 {
        forward = forward.insert(keyno(key), keyno(key));
    }
    for key in (0u32..=200).rev() {
        reverse = reverse.insert(keyno(key), keyno(key));
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn deep_paths_are_insertion_order_independent() {
    let mut forward = SkyMap::new();
    let mut reverse = SkyMap::new();
    for key in 0u32..=40 {
        forward = forward.insert_deep([0, key].map(keyno), keyno(key));
    }
    for key in (0u32..=40).rev() {
        reverse = reverse.insert_deep([0, key].map(keyno), keyno(key));
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn mixed_key_kinds_are_insertion_order_independent() {
    let samples = sample_values();

    let mut forward = SkyMap::new();
    for (i, key) in samples.iter().enumerate() {
        forward = forward.insert(key.clone(), keyno(i as u32));
    }
    let mut reverse = SkyMap::new();
    for (i, key) in samples.iter().enumerate().rev() {
        reverse = reverse.insert(key.clone(), keyno(i as u32));
    }

    assert_eq!(forward, reverse);
    assert_eq!(hash_of(&forward), hash_of(&reverse));
    assert_eq!(forward.cmp(&reverse), Ordering::Equal);
}

#[test]
fn differing_histories_converge_to_same_value() {
    let a = SkyMap::new()
        .insert(keyno(1), keyno(1))
        .insert(keyno(2), keyno(2))
        .insert(keyno(1), keyno(3));
    let b = SkyMap::new()
        .insert(keyno(2), keyno(2))
        .insert(keyno(1), keyno(3));

    assert_eq!(a, b);
    assert_eq!(hash_of(&a), hash_of(&b));
}

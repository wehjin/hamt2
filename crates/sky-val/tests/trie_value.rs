mod common;

use common::sample_leaf_values;
use sky_val::{SkyValue, bool, empty_map, string};
use std::panic;

#[test]
fn query_passes_through_trie() {
    let value = empty_map().insert(7, 42u32);
    assert_eq!(value.query(7), SkyValue::U32(42));
    assert_eq!(value.query(8), SkyValue::Nil);
}

#[test]
fn query_deep_passes_through_trie() {
    let value = empty_map().insert_deep([1, 2, 3], 42u32);
    assert_eq!(value.query_deep([1, 2, 3]), SkyValue::U32(42));
    assert_eq!(value.query_deep([1, 2]), empty_map().insert(3, 42u32));
    assert_eq!(value.query_deep([1, 9]), SkyValue::Nil);
}

#[test]
fn query_on_leaf_returns_nil() {
    let mut leaves = sample_leaf_values();
    leaves.push(SkyValue::Nil);
    for leaf in leaves {
        assert_eq!(leaf.query(0), SkyValue::Nil);
    }
}

#[test]
fn query_deep_on_leaf_returns_nil() {
    let mut leaves = sample_leaf_values();
    leaves.push(SkyValue::Nil);
    for leaf in leaves {
        assert_eq!(leaf.query_deep([1, 2]), SkyValue::Nil);
    }
}

#[test]
fn query_all_passes_through_trie() {
    let value = empty_map().insert(7, 42u32);
    assert_eq!(value.query_all(), vec![(SkyValue::U32(7), SkyValue::U32(42))]);
}

#[test]
fn query_all_returns_all_entries() {
    let mut got = empty_map().insert(1, 10u32).insert(2, 20u32).query_all();
    got.sort_by_key(|(k, _)| k.clone());
    assert_eq!(
        got,
        vec![
            (SkyValue::U32(1), SkyValue::U32(10)),
            (SkyValue::U32(2), SkyValue::U32(20))
        ]
    );
}

#[test]
fn query_all_on_empty_trie_is_empty() {
    assert_eq!(empty_map().query_all(), Vec::new());
}

#[test]
fn query_all_on_nil_is_empty() {
    assert_eq!(SkyValue::Nil.query_all(), Vec::new());
}

#[test]
fn query_all_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.query_all());
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn contains_passes_through_trie() {
    let value = empty_map().insert(7, 42u32).insert(8, SkyValue::Nil);
    assert!(value.contains(7));
    assert!(value.contains(8));
    assert!(!value.contains(9));
}

#[test]
fn contains_on_leaf_is_false() {
    let mut leaves = sample_leaf_values();
    leaves.push(SkyValue::Nil);
    for leaf in leaves {
        assert!(!leaf.contains(0));
    }
}

#[test]
fn insert_on_nil_promotes_to_trie() {
    let value = SkyValue::Nil.insert(7, 42u32);
    assert_eq!(value.query(7), SkyValue::U32(42));
}

#[test]
fn insert_on_trie_passes_through_and_preserves_original() {
    let base = empty_map().insert(1, 10u32);
    let out = base.insert(2, 20u32);
    assert_eq!(base.query(2), SkyValue::Nil);
    assert_eq!(out.query(1), SkyValue::U32(10));
    assert_eq!(out.query(2), SkyValue::U32(20));
}

#[test]
fn insert_overwrites_existing_key() {
    let value = empty_map().insert(1, 10u32);
    let out = value.insert(1, 99u32);
    assert_eq!(out.query(1), SkyValue::U32(99));
}

#[test]
fn insert_deep_on_nil_promotes_to_trie() {
    let value = SkyValue::Nil.insert_deep([1, 2, 3], 42u32);
    assert_eq!(value.query_deep([1, 2, 3]), SkyValue::U32(42));
}

#[test]
fn insert_deep_on_trie_passes_through_and_preserves_original() {
    let base = empty_map().insert_deep([1, 2], 10u32);
    let out = base.insert_deep([1, 3], 20u32);
    assert_eq!(base.query_deep([1, 3]), SkyValue::Nil);
    assert_eq!(out.query_deep([1, 2]), SkyValue::U32(10));
    assert_eq!(out.query_deep([1, 3]), SkyValue::U32(20));
}

#[test]
fn insert_accepts_into_types() {
    let value = SkyValue::Nil
        .insert(7, 42u32)
        .insert(8, "hello")
        .insert(b"raw".as_slice(), true)
        .insert(string("owned"), false);
    assert_eq!(value.query(7), SkyValue::U32(42));
    assert_eq!(value.query(8), string("hello"));
    assert_eq!(value.query(b"raw".as_slice()), bool(true));
    assert_eq!(value.query(string("owned")), bool(false));
}

#[test]
fn insert_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.insert(1, 1u32));
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn insert_deep_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.insert_deep([1, 2], 1u32));
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn nil_and_absent_keys_return_nil() {
    let value = empty_map().insert(7, SkyValue::Nil);
    assert_eq!(value.query(7), SkyValue::Nil);
    assert_eq!(value.query(8), SkyValue::Nil);
}

#[test]
fn nil_behaves_as_empty_trie() {
    assert_eq!(SkyValue::Nil.query(1), SkyValue::Nil);
    let value = SkyValue::Nil.insert(1, 1u32);
    assert_eq!(value.query(1), SkyValue::U32(1));
}

#[test]
fn empty_map_is_empty() {
    let value = empty_map();
    assert!(value.query_all().is_empty());
    assert!(!value.contains(1));
}

/// Runs `operation`, returning its panic message. Panics if `operation`
/// completes without panicking.
fn panic_message<R>(operation: impl FnOnce() -> R + panic::UnwindSafe) -> String {
    match panic::catch_unwind(operation) {
        Err(payload) => {
            if let Some(message) = payload.downcast_ref::<&str>() {
                (*message).to_string()
            } else if let Some(message) = payload.downcast_ref::<String>() {
                message.clone()
            } else {
                panic!("panic payload was not a string");
            }
        }
        Ok(_) => panic!("expected the operation to panic"),
    }
}

mod common;

use common::sample_leaf_values;
use sky_val::{bool, empty_map, int, keyno, nil, string};
use std::panic;

#[test]
fn query_passes_through_trie() {
    let value = empty_map().insert(keyno(7), keyno(42));
    assert_eq!(value.query(keyno(7)), keyno(42));
    assert_eq!(value.query(keyno(8)), nil());
}

#[test]
fn query_deep_passes_through_trie() {
    let value = empty_map().insert_deep([1u32, 2, 3], keyno(42));
    assert_eq!(value.query_deep([1u32, 2, 3]), keyno(42));
    assert_eq!(
        value.query_deep([1u32, 2]),
        empty_map().insert(keyno(3), keyno(42))
    );
    assert_eq!(value.query_deep([1u32, 9]), nil());
}

#[test]
fn query_on_leaf_returns_nil() {
    for leaf in sample_leaf_values() {
        assert_eq!(leaf.query(keyno(0)), nil());
    }
}

#[test]
fn query_deep_on_leaf_returns_nil() {
    for leaf in sample_leaf_values() {
        assert_eq!(leaf.query_deep([1u32, 2]), nil());
    }
}

#[test]
fn query_all_passes_through_trie() {
    let value = empty_map().insert(keyno(7), keyno(42));
    assert_eq!(value.query_all(), vec![(keyno(7), keyno(42))]);
}

#[test]
fn query_all_returns_all_entries() {
    let mut got = empty_map()
        .insert(keyno(1), keyno(10))
        .insert(keyno(2), keyno(20))
        .query_all();
    got.sort_by_key(|(k, _)| k.clone());
    assert_eq!(
        got,
        vec![(keyno(1), keyno(10)), (keyno(2), keyno(20))]
    );
}

#[test]
fn query_all_on_empty_trie_is_empty() {
    assert_eq!(empty_map().query_all(), Vec::new());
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
    let value = empty_map()
        .insert(keyno(7), keyno(42))
        .insert(keyno(8), nil());
    assert!(value.contains(keyno(7)));
    assert!(value.contains(keyno(8)));
    assert!(!value.contains(keyno(9)));
}

#[test]
fn contains_on_leaf_is_false() {
    for leaf in sample_leaf_values() {
        assert!(!leaf.contains(keyno(0)));
    }
}

#[test]
fn insert_on_trie_passes_through_and_preserves_original() {
    let base = empty_map().insert(keyno(1), keyno(10));
    let out = base.insert(keyno(2), keyno(20));
    assert_eq!(base.query(keyno(2)), nil());
    assert_eq!(out.query(keyno(1)), keyno(10));
    assert_eq!(out.query(keyno(2)), keyno(20));
}

#[test]
fn insert_overwrites_existing_key() {
    let value = empty_map().insert(keyno(1), keyno(10));
    let out = value.insert(keyno(1), keyno(99));
    assert_eq!(out.query(keyno(1)), keyno(99));
}

#[test]
fn insert_deep_on_trie_passes_through_and_preserves_original() {
    let base = empty_map().insert_deep([1u32, 2], keyno(10));
    let out = base.insert_deep([1u32, 3], keyno(20));
    assert_eq!(base.query_deep([1u32, 3]), nil());
    assert_eq!(out.query_deep([1u32, 2]), keyno(10));
    assert_eq!(out.query_deep([1u32, 3]), keyno(20));
}

#[test]
fn insert_accepts_into_types() {
    let value = nil()
        .insert(7u32, 42u32)
        .insert(8u32, "hello")
        .insert(b"raw".as_slice(), true)
        .insert(string("owned"), false)
        .insert(9i64, -5i64);
    assert_eq!(value.query(7u32), keyno(42));
    assert_eq!(value.query(8u32), string("hello"));
    assert_eq!(value.query(b"raw".as_slice()), bool(true));
    assert_eq!(value.query(string("owned")), bool(false));
    assert_eq!(value.query(9i64), int(-5));
}

#[test]
fn insert_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.insert(keyno(1), keyno(1)));
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn insert_deep_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.insert_deep([1u32, 2], keyno(1)));
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn nil_and_absent_keys_return_nil() {
    let value = empty_map().insert(keyno(7), nil());
    assert_eq!(value.query(keyno(7)), nil());
    assert_eq!(value.query(keyno(8)), nil());
}

#[test]
fn empty_map_is_empty() {
    let value = empty_map();
    assert!(value.query_all().is_empty());
    assert!(!value.contains(keyno(1)));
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

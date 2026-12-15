mod common;

use common::sample_leaf_values;
use sky_val::{keyno, nil};
use std::panic;

#[test]
fn query_on_leaf_returns_nil() {
    for leaf in sample_leaf_values() {
        assert_eq!(leaf.query(keyno(0)), nil());
    }
}

#[test]
fn query_deep_on_leaf_returns_nil() {
    for leaf in sample_leaf_values() {
        assert_eq!(leaf.query_deep([1, 2].map(keyno)), nil());
    }
}

#[test]
fn query_all_on_leaf_panics() {
    for leaf in sample_leaf_values() {
        let message = panic_message(move || leaf.query_all());
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
}

#[test]
fn contains_on_leaf_is_false() {
    for leaf in sample_leaf_values() {
        assert!(!leaf.contains(keyno(0)));
    }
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
        let message = panic_message(move || leaf.insert_deep([1, 2].map(keyno), keyno(1)));
        assert!(message.contains("leaf"), "panic message was: {message}");
    }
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

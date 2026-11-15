use sky_val::SkyValue;

#[test]
fn query_passes_through_trie() {
    let value = SkyValue::map().insert(7, 42u32);
    assert_eq!(value.query(7), SkyValue::U32(42));
    assert_eq!(value.query(8), SkyValue::Nil);
}

#[test]
fn query_deep_passes_through_trie() {
    let value = SkyValue::map().insert_deep([1, 2, 3], 42u32);
    assert_eq!(value.query_deep([1, 2, 3]), SkyValue::U32(42));
    assert_eq!(value.query_deep([1, 2]), SkyValue::map().insert(3, 42u32));
    assert_eq!(value.query_deep([1, 9]), SkyValue::Nil);
}

#[test]
fn query_on_leaf_returns_nil() {
    assert_eq!(SkyValue::U32(42).query(0), SkyValue::Nil);
    assert_eq!(SkyValue::from_bytes(vec![1, 2]).query(0), SkyValue::Nil);
    assert_eq!(SkyValue::Nil.query(0), SkyValue::Nil);
}

#[test]
fn query_deep_on_leaf_returns_nil() {
    assert_eq!(SkyValue::U32(42).query_deep([1, 2]), SkyValue::Nil);
    assert_eq!(
        SkyValue::from_bytes(vec![1, 2]).query_deep([1, 2]),
        SkyValue::Nil
    );
    assert_eq!(SkyValue::Nil.query_deep([1, 2, 3]), SkyValue::Nil);
}

#[test]
fn query_all_passes_through_trie() {
    let value = SkyValue::map().insert(7, 42u32);
    assert_eq!(value.query_all(), vec![(SkyValue::U32(7), SkyValue::U32(42))]);
}

#[test]
fn query_all_returns_all_entries() {
    let mut got = SkyValue::map().insert(1, 10u32).insert(2, 20u32).query_all();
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
    assert_eq!(SkyValue::map().query_all(), Vec::new());
}

#[test]
fn query_all_on_nil_is_empty() {
    assert_eq!(SkyValue::Nil.query_all(), Vec::new());
}

#[test]
#[should_panic(expected = "leaf")]
fn query_all_on_u32_panics() {
    let _ = SkyValue::U32(42).query_all();
}

#[test]
#[should_panic(expected = "leaf")]
fn query_all_on_bytes_panics() {
    let _ = SkyValue::from_bytes(vec![1, 2]).query_all();
}

#[test]
fn contains_passes_through_trie() {
    let value = SkyValue::map().insert(7, 42u32).insert(8, SkyValue::Nil);
    assert!(value.contains(7));
    assert!(value.contains(8));
    assert!(!value.contains(9));
}

#[test]
fn contains_on_leaf_is_false() {
    assert!(!SkyValue::U32(42).contains(0));
    assert!(!SkyValue::from_bytes(vec![1, 2]).contains(0));
    assert!(!SkyValue::Nil.contains(0));
}

#[test]
fn insert_on_nil_promotes_to_trie() {
    let value = SkyValue::Nil.insert(7, 42u32);
    assert_eq!(value.query(7), SkyValue::U32(42));
}

#[test]
fn insert_on_trie_passes_through_and_preserves_original() {
    let base = SkyValue::map().insert(1, 10u32);
    let out = base.insert(2, 20u32);
    assert_eq!(base.query(2), SkyValue::Nil);
    assert_eq!(out.query(1), SkyValue::U32(10));
    assert_eq!(out.query(2), SkyValue::U32(20));
}

#[test]
fn insert_overwrites_existing_key() {
    let value = SkyValue::map().insert(1, 10u32);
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
    let base = SkyValue::map().insert_deep([1, 2], 10u32);
    let out = base.insert_deep([1, 3], 20u32);
    assert_eq!(base.query_deep([1, 3]), SkyValue::Nil);
    assert_eq!(out.query_deep([1, 2]), SkyValue::U32(10));
    assert_eq!(out.query_deep([1, 3]), SkyValue::U32(20));
}

#[test]
fn insert_accepts_into_types() {
    let value = SkyValue::Nil.insert(7, 42u32).insert(8, "hello");
    assert_eq!(value.query(7), SkyValue::U32(42));
    assert_eq!(value.query(8), SkyValue::from_bytes(b"hello"));
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_on_u32_panics() {
    let _ = SkyValue::U32(42).insert(1, 1u32);
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_on_bytes_panics() {
    let _ = SkyValue::from_bytes(vec![1, 2]).insert(1, 1u32);
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_deep_on_u32_panics() {
    let _ = SkyValue::U32(42).insert_deep([1, 2], 1u32);
}

#[test]
#[should_panic(expected = "leaf")]
fn insert_deep_on_bytes_panics() {
    let _ = SkyValue::from_bytes(vec![1, 2]).insert_deep([1], 1u32);
}

#[test]
fn nil_and_absent_keys_return_nil() {
    let value = SkyValue::map().insert(7, SkyValue::Nil);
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
fn trie_constructor_is_empty() {
    let value = SkyValue::map();
    assert!(value.query_all().is_empty());
    assert!(!value.contains(1));
}

#[test]
fn byte_key_round_trips() {
    let value = SkyValue::map()
        .insert("name", 42u32)
        .insert(b"raw".as_slice(), 7u32);
    assert_eq!(value.query("name"), SkyValue::U32(42));
    assert_eq!(value.query(b"raw".as_slice()), SkyValue::U32(7));
}

#[test]
fn nil_key_round_trips() {
    let value = SkyValue::map().insert(SkyValue::Nil, 9u32);
    assert_eq!(value.query(SkyValue::Nil), SkyValue::U32(9));
    assert!(value.contains(SkyValue::Nil));
}

#[test]
fn trie_key_round_trips() {
    let key = SkyValue::map().insert(1, 1u32);
    let value = SkyValue::map().insert(key.clone(), 99u32);
    assert_eq!(value.query(key), SkyValue::U32(99));
}

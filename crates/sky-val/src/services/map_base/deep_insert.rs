use crate::services::map_base;
use crate::{HashKey, MapBase, SkyMap, SkyValue};

/// Inserts `value` at the deep path `key`, rebuilding the path from the leaf
/// back to the root. Unchanged subtries are shared, so this is a persistent
/// operation: the input `root` is left untouched.
///
/// An intermediate key that is absent (or holds a non-subtrie value) is treated
/// as an empty subtrie, so the path is created as needed. The path must be
/// non-empty.
pub fn insert_kv_deep(root: MapBase, key: &[SkyValue], value: SkyValue) -> MapBase {
    assert!(!key.is_empty(), "empty deep path");

    fn go(mb: MapBase, key: &[SkyValue], value: SkyValue) -> MapBase {
        let Some((head, rest)) = key.split_first() else {
            unreachable!("empty deep path");
        };
        if rest.is_empty() {
            map_base::insert_kv(mb, HashKey::new(head.clone()), value)
        } else {
            let child = match map_base::query_value(mb.clone(), HashKey::new(head.clone())) {
                Some(SkyValue::Map(sky_trie)) => sky_trie.root,
                _ => MapBase::empty(),
            };
            let new_child = go(child, rest, value);
            map_base::insert_kv(
                mb,
                HashKey::new(head.clone()),
                SkyValue::Map(SkyMap { root: new_child }),
            )
        }
    }

    go(root, key, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyno;
    use crate::services::map_base;

    #[test]
    fn insert_deep_and_query() {
        let root = MapBase::empty();
        let root = insert_kv_deep(root, &[keyno(1), keyno(2), keyno(3)], keyno(42));
        assert_eq!(
            map_base::query_value_deep_ref(&root, &[keyno(1), keyno(2), keyno(3)]).cloned(),
            Some(keyno(42))
        );

        // Sibling paths coexist.
        let root = insert_kv_deep(root, &[keyno(1), keyno(2), keyno(4)], keyno(43));
        assert_eq!(
            map_base::query_value_deep_ref(&root, &[keyno(1), keyno(2), keyno(3)]).cloned(),
            Some(keyno(42))
        );
        assert_eq!(
            map_base::query_value_deep_ref(&root, &[keyno(1), keyno(2), keyno(4)]).cloned(),
            Some(keyno(43))
        );
    }

    #[test]
    fn insert_deep_is_persistent() {
        let root = MapBase::empty();
        let next = insert_kv_deep(root.clone(), &[keyno(1), keyno(2), keyno(3)], keyno(42));
        // The original root is unchanged.
        assert_eq!(
            map_base::query_value_deep_ref(&root, &[keyno(1), keyno(2), keyno(3)]),
            None
        );
        assert_eq!(
            map_base::query_value_deep_ref(&next, &[keyno(1), keyno(2), keyno(3)]).cloned(),
            Some(keyno(42))
        );
    }

    #[test]
    fn insert_deep_creates_missing_path() {
        let root = MapBase::empty();
        let root = insert_kv_deep(root, &[keyno(5), keyno(6), keyno(7), keyno(8)], keyno(99));
        assert_eq!(
            map_base::query_value_deep_ref(&root, &[keyno(5), keyno(6), keyno(7), keyno(8)])
                .cloned(),
            Some(keyno(99))
        );
    }

    #[test]
    #[should_panic(expected = "empty deep path")]
    fn insert_deep_empty_path_panics() {
        let root = MapBase::empty();
        let _ = insert_kv_deep(root, &[], keyno(1));
    }
}

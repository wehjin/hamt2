use crate::services::map_base;
use crate::{HashKey, MapBase, SkyValue};

pub fn query_value_deep_ref<'a>(root: &'a MapBase, key: &[SkyValue]) -> Option<&'a SkyValue> {
    assert!(!key.is_empty(), "empty deep path");

    fn go<'a>(map_base: &'a MapBase, key: &[SkyValue]) -> Option<&'a SkyValue> {
        let Some((head, rest)) = key.split_first() else {
            unreachable!("empty deep path");
        };
        let value = map_base::query_value_ref(map_base, &HashKey::new(head.clone()))?;
        if rest.is_empty() {
            Some(value)
        } else {
            let SkyValue::Map(sky_trie) = value else {
                return None;
            };
            go(&sky_trie.root, rest)
        }
    }

    go(root, key)
}

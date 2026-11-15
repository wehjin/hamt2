use crate::{HashKey, MapBase, TrieValue, map_base};

/// An immutable, persistent trie. `Clone` is a cheap snapshot (structural
/// sharing via `Arc`), and every insert returns a new trie, leaving the
/// original unchanged.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkyTrie {
    pub(crate) root: MapBase,
}

impl Default for SkyTrie {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyTrie {
    pub fn new() -> Self {
        Self {
            root: MapBase::empty(),
        }
    }

    pub fn list_keys(&self) -> Vec<TrieValue> {
        self.query_all().into_iter().map(|(key, _)| key).collect()
    }

    /// Inserts `value` at `key`, returning a new trie. The original is unchanged.
    pub fn insert(&self, key: impl Into<TrieValue>, value: impl Into<TrieValue>) -> SkyTrie {
        let root = map_base::insert_kv(self.root.clone(), HashKey::new(key.into()), value.into());
        SkyTrie { root }
    }

    /// Inserts `value` at the deep path `path`, returning a new trie. The
    /// original is unchanged.
    pub fn insert_deep<I>(&self, path: I, value: impl Into<TrieValue>) -> SkyTrie
    where
        I: IntoIterator,
        I::Item: Into<TrieValue>,
    {
        let path: Vec<TrieValue> = path.into_iter().map(Into::into).collect();
        let root = map_base::insert_kv_deep(self.root.clone(), &path, value.into());
        SkyTrie { root }
    }

    /// Returns the value stored at `key`, or `None` if absent.
    pub fn query(&self, key: impl Into<TrieValue>) -> Option<TrieValue> {
        map_base::query_value(self.root.clone(), HashKey::new(key.into()))
    }

    /// Returns the u32 value stored at `key`, or `None` if absent or not a u32.
    pub fn query_u32(&self, key: impl Into<TrieValue>) -> Option<u32> {
        self.query(key).and_then(|value| value.as_u32())
    }

    /// Returns all keys and values in this trie.
    pub fn query_all(&self) -> Vec<(TrieValue, TrieValue)> {
        map_base::query_keys_values(self.root.clone())
    }

    /// Returns the value stored at the deep path `path`, or `None` if absent.
    pub fn query_deep<I>(&self, path: I) -> Option<TrieValue>
    where
        I: IntoIterator,
        I::Item: Into<TrieValue>,
    {
        let path: Vec<TrieValue> = path.into_iter().map(Into::into).collect();
        map_base::query_value_deep(self.root.clone(), &path)
    }
}

#[cfg(test)]
mod tests {
    use crate::{SkyTrie, TrieValue};

    #[test]
    fn insert_returns_new_trie() {
        let trie = SkyTrie::new();
        let next = trie.insert(7, 7);
        assert_eq!(trie.query(7), None);
        assert_eq!(next.query(7), Some(TrieValue::U32(7)));
    }

    #[test]
    fn insert_deep_returns_new_trie() {
        let trie = SkyTrie::new();
        let next = trie.insert_deep([1, 2, 3], 42);
        assert_eq!(trie.query_deep([1, 2, 3]), None);
        assert_eq!(next.query_deep([1, 2, 3]), Some(TrieValue::U32(42)));
    }

    #[test]
    fn query_deep_returns_trie() {
        let trie = SkyTrie::new().insert_deep([1, 2, 3], 42);
        let sub = match trie.query_deep([1, 2]) {
            Some(TrieValue::Trie(t)) => t,
            _ => panic!("expected trie"),
        };
        assert_eq!(sub.query(3), Some(TrieValue::U32(42)));
        assert_eq!(trie.query_deep([1, 9]), None);
    }
}

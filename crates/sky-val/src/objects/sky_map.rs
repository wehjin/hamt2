use crate::{HashKey, MapBase, SkyValue, map_base};

/// An immutable, persistent trie. `Clone` is a cheap snapshot (structural
/// sharing via `Arc`), and every insert returns a new trie, leaving the
/// original unchanged.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkyMap {
    pub(crate) root: MapBase,
}

impl Default for SkyMap {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyMap {
    pub fn new() -> Self {
        Self {
            root: MapBase::empty(),
        }
    }

    pub fn list_keys(&self) -> Vec<SkyValue> {
        self.query_all().into_iter().map(|(key, _)| key).collect()
    }

    /// Inserts `value` at `key`, returning a new trie. The original is unchanged.
    pub fn insert(&self, key: impl Into<SkyValue>, value: impl Into<SkyValue>) -> SkyMap {
        let root = map_base::insert_kv(self.root.clone(), HashKey::new(key.into()), value.into());
        SkyMap { root }
    }

    /// Inserts `value` at the deep path `path`, returning a new trie. The
    /// original is unchanged.
    pub fn insert_deep<I>(&self, path: I, value: impl Into<SkyValue>) -> SkyMap
    where
        I: IntoIterator,
        I::Item: Into<SkyValue>,
    {
        let path: Vec<SkyValue> = path.into_iter().map(Into::into).collect();
        let root = map_base::insert_kv_deep(self.root.clone(), &path, value.into());
        SkyMap { root }
    }

    /// Returns the value stored at `key`, or `None` if absent.
    pub fn get(&self, key: impl Into<SkyValue>) -> Option<&SkyValue> {
        let key = HashKey::new(key.into());
        map_base::query_value_ref(&self.root, &key)
    }

    /// Returns the u32 value stored at `key`, or `None` if absent or not a u32.
    pub fn query_u32(&self, key: impl Into<SkyValue>) -> Option<u32> {
        self.get(key).and_then(|value| value.as_u32())
    }

    /// Returns all keys and values in this trie.
    pub fn query_all(&self) -> Vec<(SkyValue, SkyValue)> {
        map_base::query_keys_values(self.root.clone())
    }

    /// Returns the value stored at the deep path `path`, or `None` if absent.
    pub fn query_deep<I>(&self, path: I) -> Option<SkyValue>
    where
        I: IntoIterator,
        I::Item: Into<SkyValue>,
    {
        let path: Vec<SkyValue> = path.into_iter().map(Into::into).collect();
        map_base::query_value_deep(self.root.clone(), &path)
    }
}

#[cfg(test)]
mod tests {
    use crate::{SkyMap, SkyValue};

    #[test]
    fn insert_returns_new_trie() {
        let trie = SkyMap::new();
        let next = trie.insert(7, 7);
        assert_eq!(trie.get(7), None);
        assert_eq!(next.get(7), Some(&SkyValue::U32(7)));
    }

    #[test]
    fn insert_deep_returns_new_trie() {
        let trie = SkyMap::new();
        let next = trie.insert_deep([1, 2, 3], 42);
        assert_eq!(trie.query_deep([1, 2, 3]), None);
        assert_eq!(next.query_deep([1, 2, 3]), Some(SkyValue::U32(42)));
    }

    #[test]
    fn query_deep_returns_trie() {
        let trie = SkyMap::new().insert_deep([1, 2, 3], 42);
        let sub = match trie.query_deep([1, 2]) {
            Some(SkyValue::Map(t)) => t,
            _ => panic!("expected trie"),
        };
        assert_eq!(sub.get(3), Some(&SkyValue::U32(42)));
        assert_eq!(trie.query_deep([1, 9]), None);
    }
}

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

impl From<()> for SkyMap {
    fn from(_: ()) -> Self {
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

    /// Returns the value stored at the deep path `path`, or `None` if absent.
    pub fn get_in<I>(&self, path: I) -> Option<&SkyValue>
    where
        I: IntoIterator,
        I::Item: Into<SkyValue>,
    {
        let path: Vec<SkyValue> = path.into_iter().map(Into::into).collect();
        map_base::query_value_deep_ref(&self.root, &path)
    }

    /// Returns all keys and values in this trie.
    pub fn query_all(&self) -> Vec<(SkyValue, SkyValue)> {
        map_base::query_keys_values(self.root.clone())
    }

    /// Removes the value at `key`, returning a new trie and the removed value
    /// (if the key was present). The original is unchanged.
    pub fn remove(&self, key: impl Into<SkyValue>) -> (SkyMap, Option<SkyValue>) {
        let (root, removed) = map_base::remove_kv(self.root.clone(), HashKey::new(key.into()));
        (SkyMap { root }, removed)
    }
}

#[cfg(test)]
mod tests {
    use crate::{SkyMap, SkyValue, keyno};

    #[test]
    fn insert_returns_new_trie() {
        let trie = SkyMap::new();
        let next = trie.insert(keyno(7), keyno(7));
        assert_eq!(trie.get(keyno(7)), None);
        assert_eq!(next.get(keyno(7)), Some(&keyno(7)));
    }

    #[test]
    fn insert_deep_returns_new_trie() {
        let trie = SkyMap::new();
        let next = trie.insert_deep([1u32, 2, 3], keyno(42));
        assert_eq!(trie.get_in([1u32, 2, 3]), None);
        assert_eq!(next.get_in([1u32, 2, 3]), Some(&keyno(42)));
    }

    #[test]
    fn remove_returns_new_trie() {
        let trie = SkyMap::new().insert(keyno(7), keyno(7));
        let (next, removed) = trie.remove(keyno(7));
        assert_eq!(trie.get(keyno(7)), Some(&keyno(7)));
        assert_eq!(removed, Some(keyno(7)));
        assert_eq!(next.get(keyno(7)), None);
    }

    #[test]
    fn query_deep_returns_trie() {
        let trie = SkyMap::new().insert_deep([1u32, 2, 3], keyno(42));
        let sub = match trie.get_in([1u32, 2]) {
            Some(SkyValue::Map(t)) => t,
            _ => panic!("expected trie"),
        };
        assert_eq!(sub.get(keyno(3)), Some(&keyno(42)));
        assert_eq!(trie.get_in([1u32, 9]), None);
    }
}

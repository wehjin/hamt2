use crate::SkyMap;

/// A trie key or stored value: a u32, a nested trie, raw bytes, or nil.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum SkyValue {
    U32(u32),
    Map(SkyMap),
    Bytes(Vec<u8>),
    Nil,
}

impl SkyValue {
    /// A fresh, empty `Map` variant — an empty map wrapped as a `SkyValue`.
    pub fn map() -> SkyValue {
        SkyValue::Map(SkyMap::new())
    }

    /// The `u32` if this value is `U32`, otherwise `None`.
    pub fn as_u32(&self) -> Option<u32> {
        match self {
            SkyValue::U32(u) => Some(*u),
            _ => None,
        }
    }

    /// Returns the value stored at `key`, or `Nil` if absent. Non-`Trie`
    /// variants are leaves with nothing below them.
    pub fn query(&self, key: impl Into<SkyValue>) -> SkyValue {
        match self {
            SkyValue::Map(trie) => trie.get(key).unwrap_or(SkyValue::Nil),
            _ => SkyValue::Nil,
        }
    }

    /// Returns the value stored at the deep path `path`, or `Nil` if absent.
    /// Non-`Trie` variants are leaves with nothing below them.
    pub fn query_deep<I>(&self, path: I) -> SkyValue
    where
        I: IntoIterator,
        I::Item: Into<SkyValue>,
    {
        match self {
            SkyValue::Map(trie) => trie.query_deep(path).unwrap_or(SkyValue::Nil),
            _ => SkyValue::Nil,
        }
    }

    /// Returns all `(key, value)` pairs in this value's trie. `Nil` and an
    /// empty `Trie` yield an empty collection; leaf variants panic.
    pub fn query_all(&self) -> Vec<(SkyValue, SkyValue)> {
        match self {
            SkyValue::Map(trie) => trie.query_all(),
            SkyValue::Nil => Vec::new(),
            _ => panic!("cannot enumerate a leaf value"),
        }
    }

    /// Returns whether `key` is present. For a `Trie`, this is true even when
    /// the stored value is `Nil`; leaves have no keys, so return `false`.
    pub fn contains(&self, key: impl Into<SkyValue>) -> bool {
        match self {
            SkyValue::Map(trie) => trie.get(key).is_some(),
            _ => false,
        }
    }

    /// Inserts `value` at `key` into a new `SkyValue`. `Nil` promotes to a
    /// fresh trie, `Trie` passes through, and leaf variants panic.
    pub fn insert(&self, key: impl Into<SkyValue>, value: impl Into<SkyValue>) -> SkyValue {
        match self {
            SkyValue::Map(trie) => SkyValue::Map(trie.insert(key, value)),
            SkyValue::Nil => SkyValue::Map(SkyMap::new().insert(key, value)),
            _ => panic!("cannot insert into a leaf value"),
        }
    }

    /// Inserts `value` at the deep path `path` into a new `SkyValue`. `Nil`
    /// promotes to a fresh trie, `Trie` passes through, and leaf variants panic.
    pub fn insert_deep<I>(&self, path: I, value: impl Into<SkyValue>) -> SkyValue
    where
        I: IntoIterator,
        I::Item: Into<SkyValue>,
    {
        match self {
            SkyValue::Map(trie) => SkyValue::Map(trie.insert_deep(path, value)),
            SkyValue::Nil => SkyValue::Map(SkyMap::new().insert_deep(path, value)),
            _ => panic!("cannot insert into a leaf value"),
        }
    }
}

impl From<SkyMap> for SkyValue {
    fn from(t: SkyMap) -> Self {
        Self::Map(t)
    }
}

impl From<u32> for SkyValue {
    fn from(v: u32) -> Self {
        Self::U32(v)
    }
}

impl From<&[u8]> for SkyValue {
    fn from(value: &[u8]) -> Self {
        let vec = Vec::from(value);
        SkyValue::Bytes(vec)
    }
}

impl<const N: usize> From<[u8; N]> for SkyValue {
    fn from(v: [u8; N]) -> Self {
        Self::Bytes(v.to_vec())
    }
}

impl From<&Vec<u8>> for SkyValue {
    fn from(value: &Vec<u8>) -> Self {
        SkyValue::Bytes(value.to_owned())
    }
}
impl From<Vec<u8>> for SkyValue {
    fn from(value: Vec<u8>) -> Self {
        SkyValue::Bytes(value)
    }
}
impl From<&str> for SkyValue {
    fn from(value: &str) -> Self {
        let vec = value.as_bytes().to_vec();
        SkyValue::Bytes(vec)
    }
}
impl From<&String> for SkyValue {
    fn from(value: &String) -> Self {
        let vec = value.as_bytes().to_vec();
        SkyValue::Bytes(vec)
    }
}
impl From<String> for SkyValue {
    fn from(value: String) -> Self {
        let vec = value.as_bytes().to_vec();
        SkyValue::Bytes(vec)
    }
}

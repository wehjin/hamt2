use crate::{SkyBytes, SkyMap};

/// An in-memory value: a keyno, a nested map, raw bytes, a string, a
/// keyword, an i64, a bool, or nil.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum SkyValue {
    Map(SkyMap),
    Bytes(SkyBytes),
    Keyword(String),
    String(String),
    Keyno(u32),
    Integer(i64),
    Bool(bool),
    Nil,
}

impl SkyValue {
    /// The `u32` if this value is `Keyno`, otherwise `None`.
    pub fn as_keyno(&self) -> Option<u32> {
        match self {
            SkyValue::Keyno(u) => Some(*u),
            _ => None,
        }
    }

    /// The bytes if this value is `Bytes`, otherwise `None`.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            SkyValue::Bytes(b) => Some(b.as_slice()),
            _ => None,
        }
    }

    /// The `bool` if this value is `Bool`, otherwise `None`.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            SkyValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// The `i64` if this value is `Integer`, otherwise `None`.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            SkyValue::Integer(v) => Some(*v),
            _ => None,
        }
    }

    /// The `str` if this value is `String`, otherwise `None`.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            SkyValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// The keyword string if this value is `Keyword`, otherwise `None`.
    pub fn as_keyword(&self) -> Option<&str> {
        match self {
            SkyValue::Keyword(k) => Some(k.as_str()),
            _ => None,
        }
    }

    /// Whether this value is `Nil`.
    pub fn is_nil(&self) -> bool {
        matches!(self, SkyValue::Nil)
    }

    /// Returns the value stored at `key`, or `Nil` if absent. Non-`Map`
    /// variants are leaves with nothing below them.
    pub fn query(&self, key: SkyValue) -> SkyValue {
        match self {
            SkyValue::Map(trie) => trie.get(key).cloned().unwrap_or(SkyValue::Nil),
            _ => SkyValue::Nil,
        }
    }

    /// Returns the value stored at the deep path `path`, or `Nil` if absent.
    /// Non-`Map` variants are leaves with nothing below them.
    pub fn query_deep(&self, path: impl IntoIterator<Item = SkyValue>) -> SkyValue {
        match self {
            SkyValue::Map(trie) => trie.get_in(path).cloned().unwrap_or(SkyValue::Nil),
            _ => SkyValue::Nil,
        }
    }

    /// Returns all `(key, value)` pairs in this value's trie. `Nil` and an
    /// empty `Map` yield an empty collection; leaf variants panic.
    pub fn query_all(&self) -> Vec<(SkyValue, SkyValue)> {
        match self {
            SkyValue::Map(trie) => trie.query_all(),
            SkyValue::Nil => Vec::new(),
            _ => panic!("cannot enumerate a leaf value"),
        }
    }

    /// Returns whether `key` is present. For a `Map`, this is true even when
    /// the stored value is `Nil`; leaves have no keys, so return `false`.
    pub fn contains(&self, key: SkyValue) -> bool {
        match self {
            SkyValue::Map(trie) => trie.get(key).is_some(),
            _ => false,
        }
    }

    /// Inserts `value` at `key` into a new `SkyValue`. `Nil` promotes to a
    /// fresh trie, `Map` passes through, and leaf variants panic.
    pub fn insert(&self, key: SkyValue, value: SkyValue) -> SkyValue {
        match self {
            SkyValue::Map(trie) => SkyValue::Map(trie.insert(key, value)),
            SkyValue::Nil => SkyValue::Map(SkyMap::new().insert(key, value)),
            _ => panic!("cannot insert into a leaf value"),
        }
    }

    /// Inserts `value` at the deep path `path` into a new `SkyValue`. `Nil`
    /// promotes to a fresh trie, `Map` passes through, and leaf variants panic.
    pub fn insert_deep(
        &self,
        path: impl IntoIterator<Item = SkyValue>,
        value: SkyValue,
    ) -> SkyValue {
        match self {
            SkyValue::Map(trie) => SkyValue::Map(trie.insert_deep(path, value)),
            SkyValue::Nil => SkyValue::Map(SkyMap::new().insert_deep(path, value)),
            _ => panic!("cannot insert into a leaf value"),
        }
    }
}

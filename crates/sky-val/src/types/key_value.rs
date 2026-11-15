use crate::{HashKey, MapBase, SkyMap, SkyValue};
use std::sync::Arc;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum KeyValue {
    Int { key: SkyValue, value: u32 },
    Subtrie { key: SkyValue, value: MapBase },
    Bytes { key: SkyValue, value: Arc<[u8]> },
    Nil { key: SkyValue },
}

impl KeyValue {
    pub fn as_key(&self) -> &SkyValue {
        match self {
            KeyValue::Int { key, .. } => key,
            KeyValue::Subtrie { key, .. } => key,
            KeyValue::Bytes { key, .. } => key,
            KeyValue::Nil { key } => key,
        }
    }

    /// Reconstructs the stored value as a `TrieValue` (`Bytes` is copied).
    pub fn to_value(&self) -> SkyValue {
        match self {
            KeyValue::Int { value, .. } => SkyValue::U32(*value),
            KeyValue::Subtrie { value, .. } => SkyValue::Map(SkyMap {
                root: value.clone(),
            }),
            KeyValue::Bytes { value, .. } => SkyValue::Bytes(value.to_vec()),
            KeyValue::Nil { .. } => SkyValue::Nil,
        }
    }

    pub fn from_hash_key_trie_value(key: HashKey, value: SkyValue) -> KeyValue {
        Self::from_trie_key_trie_value(key.into_value(), value)
    }

    pub fn from_trie_key_trie_value(key: SkyValue, value: SkyValue) -> KeyValue {
        match value {
            SkyValue::U32(n) => Self::Int { key, value: n },
            SkyValue::Map(sky_trie) => Self::Subtrie {
                key,
                value: sky_trie.root,
            },
            SkyValue::Bytes(bytes) => Self::Bytes {
                key,
                value: bytes.into(),
            },
            SkyValue::Nil => Self::Nil { key },
        }
    }

    pub fn to_trie_key_trie_value(&self) -> (SkyValue, SkyValue) {
        (self.as_key().clone(), self.to_value())
    }

    pub fn replace_value(self, value: SkyValue) -> Self {
        let key = self.as_key().clone();
        Self::from_trie_key_trie_value(key, value)
    }
}

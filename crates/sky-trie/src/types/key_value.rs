use crate::{HashKey, MapBase, SkyTrie, TrieValue};
use std::sync::Arc;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum KeyValue {
    Int { key: TrieValue, value: u32 },
    Subtrie { key: TrieValue, value: MapBase },
    Bytes { key: TrieValue, value: Arc<[u8]> },
    Nil { key: TrieValue },
}

impl KeyValue {
    pub fn as_key(&self) -> &TrieValue {
        match self {
            KeyValue::Int { key, .. } => key,
            KeyValue::Subtrie { key, .. } => key,
            KeyValue::Bytes { key, .. } => key,
            KeyValue::Nil { key } => key,
        }
    }

    /// Reconstructs the stored value as a `TrieValue` (`Bytes` is copied).
    pub fn to_value(&self) -> TrieValue {
        match self {
            KeyValue::Int { value, .. } => TrieValue::U32(*value),
            KeyValue::Subtrie { value, .. } => TrieValue::Trie(SkyTrie {
                root: value.clone(),
            }),
            KeyValue::Bytes { value, .. } => TrieValue::Bytes(value.to_vec()),
            KeyValue::Nil { .. } => TrieValue::Nil,
        }
    }

    pub fn from_hash_key_trie_value(key: HashKey, value: TrieValue) -> KeyValue {
        Self::from_trie_key_trie_value(key.into_value(), value)
    }

    pub fn from_trie_key_trie_value(key: TrieValue, value: TrieValue) -> KeyValue {
        match value {
            TrieValue::U32(n) => Self::Int { key, value: n },
            TrieValue::Trie(sky_trie) => Self::Subtrie {
                key,
                value: sky_trie.root,
            },
            TrieValue::Bytes(bytes) => Self::Bytes {
                key,
                value: bytes.into(),
            },
            TrieValue::Nil => Self::Nil { key },
        }
    }

    pub fn to_trie_key_trie_value(&self) -> (TrieValue, TrieValue) {
        (self.as_key().clone(), self.to_value())
    }

    pub fn replace_value(self, value: TrieValue) -> Self {
        let key = self.as_key().clone();
        Self::from_trie_key_trie_value(key, value)
    }
}

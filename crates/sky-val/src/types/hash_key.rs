use crate::SkyValue;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashKey {
    value: SkyValue,
    level: u32,
    hash: u32,
    hash_index: u32,
    map_index: u8,
}

impl HashKey {
    pub fn sync(&self, other: SkyValue) -> Self {
        let level = self.level;
        let hash = hash_key(&other, level);
        let hash_index = self.hash_index;
        let map_index = map_index(hash, hash_index);
        Self {
            value: other,
            level,
            hash,
            hash_index,
            map_index,
        }
    }

    pub fn new(value: SkyValue) -> Self {
        let level = 1;
        let hash = hash_key(&value, level);
        let hash_index = 0;
        let map_index = map_index(hash, hash_index);
        Self {
            value,
            level,
            hash,
            hash_index,
            map_index,
        }
    }

    pub fn next(&self) -> Self {
        let hash_index = self.hash_index + 1;
        if hash_index < 5 {
            Self {
                value: self.value.clone(),
                level: self.level,
                hash: self.hash,
                hash_index,
                map_index: map_index(self.hash, hash_index),
            }
        } else {
            let level = self.level + 1;
            let hash = hash_key(&self.value, level);
            Self {
                value: self.value.clone(),
                level,
                hash,
                hash_index: 0,
                map_index: map_index(hash, 0),
            }
        }
    }

    pub fn as_value(&self) -> &SkyValue {
        &self.value
    }
    pub fn into_value(self) -> SkyValue {
        self.value
    }
    pub fn map_index(&self) -> u8 {
        self.map_index
    }
    pub fn map_bit_from_map_index(map_index: u8) -> u32 {
        0x80000000u32 >> map_index
    }
    pub fn to_map_bit(&self) -> u32 {
        Self::map_bit_from_map_index(self.map_index)
    }
}

fn map_index(hash: u32, hash_index: u32) -> u8 {
    ((hash >> 5 * hash_index) & 0x1f) as u8
}

fn hash_key(key: &impl Hash, level: u32) -> u32 {
    let mut hasher = DefaultHasher::new();
    hasher.write_u32(level);
    key.hash(&mut hasher);
    hasher.finish() as u32
}

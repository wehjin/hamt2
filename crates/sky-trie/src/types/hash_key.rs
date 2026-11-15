use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashKey {
    value: u32,
    level: u32,
    hash: u32,
    hash_index: u32,
    map_index: u8,
}

impl HashKey {
    pub const INVALID: Self = Self {
        value: 0,
        level: 0,
        hash: 0,
        hash_index: 0,
        map_index: 0,
    };

    pub fn sync(&self, other: u32) -> Self {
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

    pub fn new(value: u32) -> Self {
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
    pub fn next(mut self) -> Self {
        self.hash_index += 1;
        if self.hash_index < 5 {
            self.map_index = map_index(self.hash, self.hash_index);
            self
        } else {
            self.level += 1;
            self.hash = hash_key(&self.value, self.level);
            self.hash_index = 0;
            self.map_index = map_index(self.hash, self.hash_index);
            self
        }
    }

    pub fn value(&self) -> u32 {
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

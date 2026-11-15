use crate::services::map_base::{query_keys_values, query_value, two_kv};
use crate::types::key_value::KeyValue;
use crate::{Base, HashKey, MapBase, SlotMap, SkyValue};
use std::sync::Arc;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Slot {
    KeyValue(KeyValue),
    MapBase(MapBase),
}

impl Slot {
    pub fn one_kv(key: HashKey, value: SkyValue) -> Self {
        let key_value = KeyValue::from_hash_key_trie_value(key, value);
        Slot::KeyValue(key_value)
    }
    pub fn two_kv(
        a_key: HashKey,
        a_value: SkyValue,
        b_key: HashKey,
        b_value: SkyValue,
    ) -> Self {
        let (a_map_index, b_map_index) = (a_key.map_index(), b_key.map_index());
        if a_map_index == b_map_index {
            let map = SlotMap::set_map_index_bit(a_map_index);
            let slot = Slot::two_kv(a_key.next(), a_value, b_key.next(), b_value);
            let base = Arc::new(Base { slots: vec![slot] });
            Slot::MapBase(MapBase { map, base })
        } else {
            let map_base = two_kv(a_key, a_value, b_key, b_value);
            Slot::MapBase(map_base)
        }
    }
    pub fn replace_value(self, value: SkyValue) -> Self {
        let Slot::KeyValue(key_value) = self else {
            unreachable!("Should be a key-value slot, not a map-base slot:")
        };
        let key_value = key_value.replace_value(value);
        Slot::KeyValue(key_value)
    }
    pub fn query_key_values(&self) -> Vec<(SkyValue, SkyValue)> {
        match self {
            Slot::KeyValue(key_value) => {
                let key_value = key_value.to_trie_key_trie_value();
                vec![key_value]
            }
            Slot::MapBase(map_base) => query_keys_values(map_base.clone()),
        }
    }
    pub fn query_value(&self, key: HashKey) -> Option<SkyValue> {
        match self {
            Slot::KeyValue(kv) => {
                if key.as_value() != kv.as_key() {
                    None
                } else {
                    Some(kv.to_value())
                }
            }
            Slot::MapBase(map_base) => query_value(map_base.clone(), key.next()),
        }
    }
    pub fn test_kv(&self, key: &HashKey, value: &SkyValue) -> KvTest {
        match self {
            Slot::KeyValue(key_value) => {
                if key.as_value() == key_value.as_key() {
                    if value == &key_value.to_value() {
                        KvTest::SameValue
                    } else {
                        KvTest::ValueConflict
                    }
                } else {
                    KvTest::KeyConflict
                }
            }
            Slot::MapBase(_) => KvTest::MapBaseConflict,
        }
    }
}

pub enum KvTest {
    SameValue,
    ValueConflict,
    KeyConflict,
    MapBaseConflict,
}

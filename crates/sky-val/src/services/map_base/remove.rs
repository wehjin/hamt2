use crate::{HashKey, MapBase, Slot, SkyValue};
use std::sync::Arc;

/// Removes the value stored at `key`, returning the new trie and the removed
/// value (or `None` if the key was absent). The input is left untouched.
///
/// This mirrors `insert_kv`: a leaf slot holding the key is removed, a nested
/// trie is descended into, and a trie that shrinks to a single key-value is
/// collapsed back into a leaf so the structure stays canonical.
pub fn remove_kv(map_base: MapBase, key: HashKey) -> (MapBase, Option<SkyValue>) {
    let MapBase { map, base } = map_base;
    match map.try_base_index(&key) {
        None => (MapBase { map, base }, None),
        Some(index) => {
            let slot = base[index].clone();
            let (replacement, removed) = remove_slot(slot, &key);
            match replacement {
                Some(slot) => (
                    MapBase {
                        map,
                        base: Arc::new(base.as_ref().replace_slot(index, slot)),
                    },
                    removed,
                ),
                None => {
                    let map = map.without_key(&key);
                    if map.slot_count() == 0 {
                        (MapBase::empty(), removed)
                    } else {
                        (
                            MapBase {
                                map,
                                base: Arc::new(base.as_ref().remove_slot(index)),
                            },
                            removed,
                        )
                    }
                }
            }
        }
    }
}

/// Removes `key` from a single slot. Returns `(None, Some(value))` when the
/// slot is the key's leaf and must be removed entirely, `(Some(slot), value)`
/// when a deeper trie still holds entries (possibly collapsed to a leaf), and
/// `(Some(slot), None)` when the key only shares this slot's hash bits without
/// actually being stored.
fn remove_slot(slot: Slot, key: &HashKey) -> (Option<Slot>, Option<SkyValue>) {
    match slot {
        Slot::KeyValue(kv) => {
            if kv.key() == key.as_value() {
                (None, Some(kv.value().clone()))
            } else {
                (Some(Slot::KeyValue(kv)), None)
            }
        }
        Slot::MapBase(sub) => {
            let (new_sub, removed) = remove_kv(sub, key.next());
            match removed {
                None => (Some(Slot::MapBase(new_sub)), None),
                Some(_) if new_sub.map.slot_count() == 0 => (None, removed),
                Some(_) => (Some(collapse(new_sub)), removed),
            }
        }
    }
}

/// Promotes a trie holding a single key-value up into a plain leaf, keeping the
/// result structurally identical to one built by inserting the remaining keys.
/// A single-slot trie holding another trie is a collision chain and is left
/// as-is.
fn collapse(mb: MapBase) -> Slot {
    if mb.map.slot_count() == 1 {
        let single = mb.base.as_ref()[0].clone();
        match single {
            Slot::KeyValue(kv) => Slot::KeyValue(kv),
            Slot::MapBase(_) => Slot::MapBase(mb),
        }
    } else {
        Slot::MapBase(mb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Base, HashKey, MapBase, SkyValue, Slot, SlotMap};
    use std::sync::Arc;

    fn k(n: u32) -> SkyValue {
        SkyValue::U32(n)
    }

    fn single_leaf(n: u32) -> MapBase {
        let key = HashKey::new(k(n));
        MapBase {
            map: SlotMap::set_map_index_bit(key.map_index()),
            base: Arc::new(Base {
                slots: vec![Slot::one_kv(key, k(n))],
            }),
        }
    }

    #[test]
    fn remove_absent_is_unchanged() {
        let trie = MapBase::empty();
        let (out, removed) = remove_kv(trie.clone(), HashKey::new(k(7)));
        assert_eq!(out, trie);
        assert_eq!(removed, None);
    }

    #[test]
    fn remove_existing_returns_value_and_empties() {
        let key = HashKey::new(k(7));
        let trie = single_leaf(7);
        assert_eq!(trie.map.slot_count(), 1);

        let (out, removed) = remove_kv(trie, key);
        assert_eq!(removed, Some(k(7)));
        assert_eq!(out.map.slot_count(), 0);
        assert_eq!(out, MapBase::empty());
    }

    #[test]
    fn collapse_promotes_single_key_value() {
        match collapse(single_leaf(7)) {
            Slot::KeyValue(kv) => assert_eq!(kv.value(), &k(7)),
            _ => panic!("expected key-value slot"),
        }
    }

    #[test]
    fn collapse_keeps_single_map_base() {
        let mb = MapBase {
            map: SlotMap::set_map_index_bit(0),
            base: Arc::new(Base {
                slots: vec![Slot::MapBase(MapBase::empty())],
            }),
        };
        assert!(matches!(collapse(mb), Slot::MapBase(_)));
    }
}

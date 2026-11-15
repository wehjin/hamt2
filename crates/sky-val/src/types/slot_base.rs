use crate::Slot;
use std::ops::{Deref, DerefMut, Index};

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Base {
    pub slots: Vec<Slot>,
}

impl AsRef<Base> for Base {
    fn as_ref(&self) -> &Base {
        &self
    }
}

impl Deref for Base {
    type Target = Vec<Slot>;

    fn deref(&self) -> &Self::Target {
        &self.slots
    }
}
impl DerefMut for Base {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.slots
    }
}

impl Base {
    pub fn empty() -> Self {
        Self { slots: vec![] }
    }

    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn insert_slot(&self, base_index: usize, slot: Slot) -> Self {
        let mut slots = self.slots.clone();
        slots.insert(base_index, slot);
        Self { slots }
    }

    pub fn replace_slot(&self, base_index: usize, replacement: Slot) -> Self {
        let mut new_slots = self.slots.clone();
        new_slots[base_index] = replacement;
        Self { slots: new_slots }
    }

    pub fn remove_slot(&self, base_index: usize) -> Self {
        let mut slots = self.slots.clone();
        slots.remove(base_index);
        Self { slots }
    }
}

impl Index<usize> for Base {
    type Output = Slot;
    fn index(&self, index: usize) -> &Self::Output {
        &self.slots[index]
    }
}

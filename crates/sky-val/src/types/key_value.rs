use crate::SkyValue;

/// A single stored entry: a key and its value, both held as `SkyValue`.
///
/// Stored values are kept as the `SkyValue` they were inserted with, so reads
/// can borrow the value rather than reconstruct it.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct KeyValue {
    key: SkyValue,
    value: SkyValue,
}

impl KeyValue {
    pub fn new(key: SkyValue, value: SkyValue) -> Self {
        Self { key, value }
    }

    pub fn key(&self) -> &SkyValue {
        &self.key
    }

    pub fn value(&self) -> &SkyValue {
        &self.value
    }

    /// The owned `(key, value)` pair.
    pub fn to_pair(&self) -> (SkyValue, SkyValue) {
        (self.key.clone(), self.value.clone())
    }

    pub fn replace_value(self, value: SkyValue) -> Self {
        Self { key: self.key, value }
    }
}

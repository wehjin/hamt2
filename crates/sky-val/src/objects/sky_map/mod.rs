use crate::MapBase;

pub mod iterator;
pub(crate) mod methods;

/// An immutable, persistent trie. `Clone` is a cheap snapshot (structural
/// sharing via `Arc`), and every insert returns a new trie, leaving the
/// original unchanged.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkyMap {
    pub(crate) root: MapBase,
}

impl Default for SkyMap {
    fn default() -> Self {
        Self::new()
    }
}

impl From<()> for SkyMap {
    fn from(_: ()) -> Self {
        Self::new()
    }
}

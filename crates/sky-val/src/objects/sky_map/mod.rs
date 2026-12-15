use crate::MapBase;

pub mod iterator;
pub mod methods;

/// An immutable, persistent map. `Clone` is a cheap snapshot and every insert returns a new map,
/// leaving the original unchanged.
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

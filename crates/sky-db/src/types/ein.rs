use crate::{Attr, Val};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Ein(pub u32);

impl Ein {
    pub const DB_IDENT: Self = Self(0);
    pub const DB_CARDINALITY: Self = Self(1);
    pub const DB_MAX: Self = Self(2);

    pub fn to_id(&self) -> u32 {
        self.0
    }

    /// Derive an entity or transaction id from a random nonce.
    pub fn random(nonce: &[u8]) -> Self {
        Self(universal_hash::hash(nonce, 1))
    }

    /// Derive an attribute id from its ident (content-addressed).
    pub fn attr(ident: &Attr) -> Self {
        Self(universal_hash::hash(ident.as_ident().as_bytes(), 1))
    }
}

impl From<Val> for Ein {
    fn from(val: Val) -> Self {
        match val {
            Val::Ein(e) => e,
            _ => panic!("Not an ein"),
        }
    }
}

impl From<u32> for Ein {
    fn from(i: u32) -> Self {
        Ein(i)
    }
}

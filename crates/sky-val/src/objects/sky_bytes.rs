use std::sync::Arc;

/// Raw bytes as a shared, immutable buffer. `Clone` is a cheap reference-count
/// bump, so byte values and keys can be shared across persistent trie snapshots
/// without copying the underlying bytes.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SkyBytes(Arc<[u8]>);

impl SkyBytes {
    /// The bytes as a slice.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8]> for SkyBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl From<Vec<u8>> for SkyBytes {
    fn from(v: Vec<u8>) -> Self {
        Self(v.into())
    }
}

impl From<&[u8]> for SkyBytes {
    fn from(s: &[u8]) -> Self {
        Self(s.into())
    }
}

impl<const N: usize> From<[u8; N]> for SkyBytes {
    fn from(v: [u8; N]) -> Self {
        Self(v.as_slice().into())
    }
}

impl<const N: usize> From<&[u8; N]> for SkyBytes {
    fn from(v: &[u8; N]) -> Self {
        Self(v.as_slice().into())
    }
}

impl From<&Vec<u8>> for SkyBytes {
    fn from(v: &Vec<u8>) -> Self {
        Self(v.as_slice().into())
    }
}

impl From<&str> for SkyBytes {
    fn from(s: &str) -> Self {
        Self(s.as_bytes().into())
    }
}

impl From<&String> for SkyBytes {
    fn from(s: &String) -> Self {
        Self(s.as_bytes().into())
    }
}

impl From<String> for SkyBytes {
    fn from(s: String) -> Self {
        s.into_bytes().into()
    }
}

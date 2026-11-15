#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Vid(u32);

impl Vid {
    pub fn from_id(i: u32) -> Self {
        Self(i)
    }
    pub fn to_id(&self) -> u32 {
        self.0
    }

    pub fn for_search(value: u32) -> Self {
        Self(value)
    }

    pub fn next_search(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

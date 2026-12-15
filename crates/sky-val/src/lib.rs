mod objects;
mod services;
mod types;

pub use crate::objects::*;
pub(crate) use crate::services::*;
pub(crate) use crate::types::*;

#[cfg(test)]
mod tests;

/// A `Map` variant holding `value`.
pub fn map(value: impl Into<SkyMap>) -> SkyValue {
    SkyValue::Map(value.into())
}

/// A `Nil` variant.
pub fn nil() -> SkyValue {
    SkyValue::Nil
}

/// A `Keyno` variant holding `value`.
pub fn keyno(value: u32) -> SkyValue {
    SkyValue::Keyno(value)
}

/// A `Bytes` variant holding `value`'s bytes.
pub fn bytes(value: impl AsRef<[u8]>) -> SkyValue {
    SkyValue::Bytes(SkyBytes::from(value.as_ref()))
}

/// A `Bool` variant holding `value`.
pub fn bool(value: bool) -> SkyValue {
    SkyValue::Bool(value)
}

/// An `Integer` variant holding `value`.
pub fn int(value: i64) -> SkyValue {
    SkyValue::Integer(value)
}

/// A `String` variant holding `value`.
pub fn string(value: impl Into<String>) -> SkyValue {
    SkyValue::String(value.into())
}

/// A `Keyword` variant holding `value`.
pub fn keyword(value: impl Into<String>) -> SkyValue {
    SkyValue::Keyword(value.into())
}

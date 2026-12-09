//! Fixed-width little-endian field encoding for serde.
//!
//! postcard writes integers as varints by default. The wire format uses fixed-width
//! little-endian fields instead, so that the [`ValueType`](crate::ValueType) tag describes the
//! bytes on the wire and frame sizes do not depend on the values. Fields opt in with
//! `#[serde(with = "crate::wire")]`.

use core::fmt::Formatter;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A number that is sent as its fixed-width little-endian bytes.
///
/// Implemented for all primitive integer and floating-point types.
pub trait FixedLe: Sized {
    /// Serializes the value as its little-endian bytes.
    ///
    /// ## Errors
    /// Returns the serializer's error.
    fn serialize_le<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;

    /// Deserializes the value from its little-endian bytes.
    ///
    /// ## Errors
    /// Returns the deserializer's error.
    fn deserialize_le<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>;
}

/// Implements [`FixedLe`] through `to_le_bytes` and `from_le_bytes`.
macro_rules! impl_fixed_le {
    ($($type:ty),*) => {$(
        impl FixedLe for $type {
            fn serialize_le<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.to_le_bytes().serialize(serializer)
            }

            fn deserialize_le<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <[u8; core::mem::size_of::<$type>()]>::deserialize(deserializer).map(<$type>::from_le_bytes)
            }
        }
    )*};
}

impl_fixed_le!(u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, f32, f64);

/// Serializes a field as fixed-width little-endian bytes. Used through `#[serde(with)]`.
pub(crate) fn serialize<T: FixedLe, S: Serializer>(
    value: &T,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value.serialize_le(serializer)
}

/// Deserializes a field from fixed-width little-endian bytes. Used through `#[serde(with)]`.
pub(crate) fn deserialize<'de, T: FixedLe, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    T::deserialize_le(deserializer)
}

/// Encodes a `[u8; N]` as exactly `N` bytes, for any `N`; serde itself only supports `N <= 32`.
pub(crate) mod bytes {
    use super::Formatter;
    use serde::de::{Error, SeqAccess, Visitor};
    use serde::ser::SerializeTuple;
    use serde::{Deserializer, Serializer};

    /// Serializes the array as a tuple of `N` bytes.
    pub(crate) fn serialize<const N: usize, S: Serializer>(
        value: &[u8; N],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let mut tuple = serializer.serialize_tuple(N)?;
        for byte in value {
            tuple.serialize_element(byte)?;
        }
        tuple.end()
    }

    /// Deserializes the array from a tuple of `N` bytes.
    pub(crate) fn deserialize<'de, const N: usize, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[u8; N], D::Error> {
        deserializer.deserialize_tuple(N, BytesVisitor::<N>)
    }

    /// Collects `N` bytes from a sequence.
    struct BytesVisitor<const N: usize>;

    impl<'de, const N: usize> Visitor<'de> for BytesVisitor<N> {
        type Value = [u8; N];

        fn expecting(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
            write!(formatter, "{N} bytes")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut bytes = [0; N];
            for (index, byte) in bytes.iter_mut().enumerate() {
                *byte = seq
                    .next_element()?
                    .ok_or_else(|| A::Error::invalid_length(index, &self))?;
            }
            Ok(bytes)
        }
    }
}

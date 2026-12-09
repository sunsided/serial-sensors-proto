use serde::{Deserialize, Serialize};
use uniform_array_derive::UniformArray;

/// Scalar data.
#[derive(
    Serialize,
    Deserialize,
    UniformArray,
    Default,
    Debug,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[allow(clippy::module_name_repetitions)]
// Plain data without invariants; the `unsafe` methods only reinterpret it as a slice.
#[allow(clippy::unsafe_derive_deserialize)]
#[cfg_attr(test, ensure_uniform_type::ensure_uniform_type)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[serde(bound = "T: crate::FixedLe")]
#[repr(C)]
pub struct ScalarData<T> {
    /// The value.
    #[serde(with = "crate::wire")]
    pub value: T,
}

impl<T> ScalarData<T> {
    /// Initializes a new [`ScalarData`] instance.
    pub const fn new(value: T) -> Self {
        Self { value }
    }
}

impl<T> From<T> for ScalarData<T> {
    fn from(value: T) -> Self {
        ScalarData::new(value)
    }
}

impl<T> From<[T; 1]> for ScalarData<T>
where
    T: Copy,
{
    fn from(value: [T; 1]) -> Self {
        let (x,) = value.into();
        Self::new(x)
    }
}

impl<T> From<ScalarData<T>> for [T; 1] {
    fn from(value: ScalarData<T>) -> Self {
        [value.value]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::expect_used)]
    fn test_accelerometer_data_i16_serialization() {
        let input_data = ScalarData::<i16>::new(100);

        // The deserialization target buffer.
        let mut buffer = [0_u8; 1024];

        // Serialize the data
        let num_serialized = postcard::to_slice(&input_data, &mut buffer)
            .map(|bytes| bytes.len())
            .expect("Failed to serialize");

        // Ensure the serialized length is correct
        assert_eq!(num_serialized, 2);

        // Ensure the serialized content is correct
        let expected_bytes: [u8; 2] = 100_i16.to_le_bytes();
        assert_eq!(&buffer[..num_serialized], &expected_bytes);

        // Deserialize the data
        let result = postcard::take_from_bytes(&buffer)
            .map(|(value, rest)| (value, buffer.len() - rest.len()))
            .expect("Failed to deserialize");
        let deserialized: ScalarData<i16> = result.0;
        let count = result.1;

        // Ensure the deserialized content is correct
        assert_eq!(deserialized, input_data);
        assert_eq!(count, 2);
    }

    #[test]
    #[allow(clippy::float_cmp)]
    fn test_index() {
        let reading = ScalarData::<f32> { value: 12.0 };

        assert_eq!(reading[0], 12.0);
        assert_eq!(reading.len(), 1);
        assert!(!reading.is_empty());
    }
}

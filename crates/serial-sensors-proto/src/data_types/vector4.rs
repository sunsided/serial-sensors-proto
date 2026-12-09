use serde::{Deserialize, Serialize};
use uniform_array_derive::UniformArray;

/// A four-dimensional vector, Quaternion, etc.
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
pub struct Vector4Data<T> {
    /// First vector component.
    /// In quaternions, this resembles the `x` axis.
    #[serde(with = "crate::wire")]
    pub a: T,
    /// Second vector component.
    /// In quaternions, this resembles the `y` axis.
    #[serde(with = "crate::wire")]
    pub b: T,
    /// Third vector component.
    /// In quaternions, this resembles the `z` axis.
    #[serde(with = "crate::wire")]
    pub c: T,
    /// Third vector component.
    /// In quaternions, this resembles the `d` axis.
    #[serde(with = "crate::wire")]
    pub d: T,
}

impl<T> Vector4Data<T> {
    /// Initializes a new [`Vector4Data`] instance.
    pub const fn new(a: T, b: T, c: T, d: T) -> Self {
        Self { a, b, c, d }
    }
}

impl<T> From<(T, T, T, T)> for Vector4Data<T> {
    fn from(value: (T, T, T, T)) -> Self {
        Vector4Data::new(value.0, value.1, value.2, value.3)
    }
}

impl<T> From<Vector4Data<T>> for (T, T, T, T) {
    fn from(value: Vector4Data<T>) -> Self {
        (value.a, value.b, value.c, value.d)
    }
}

impl<T> From<[T; 4]> for Vector4Data<T>
where
    T: Copy,
{
    fn from(value: [T; 4]) -> Self {
        let (a, b, c, d) = value.into();
        Self::new(a, b, c, d)
    }
}

impl<T> From<Vector4Data<T>> for [T; 4] {
    fn from(value: Vector4Data<T>) -> Self {
        [value.a, value.b, value.c, value.d]
    }
}

#[cfg(feature = "quaternion")]
#[cfg_attr(docsrs, doc(cfg(feature = "quaternion")))]
impl From<Vector4Data<f32>> for micromath::Quaternion {
    fn from(value: Vector4Data<f32>) -> Self {
        micromath::Quaternion::new(value.a, value.b, value.c, value.d)
    }
}

#[cfg(feature = "quaternion")]
#[cfg_attr(docsrs, doc(cfg(feature = "quaternion")))]
impl From<micromath::Quaternion> for Vector4Data<f32> {
    fn from(value: micromath::Quaternion) -> Self {
        Self {
            a: value.x(),
            b: value.y(),
            c: value.z(),
            d: value.w(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::expect_used)]
    fn test_accelerometer_data_i16_serialization() {
        let accel_data = Vector4Data::<i16>::new(100, 200, -300, 12);

        // The deserialization target buffer.
        let mut buffer = [0_u8; 1024];

        // Serialize the data
        let num_serialized = postcard::to_slice(&accel_data, &mut buffer)
            .map(|bytes| bytes.len())
            .expect("Failed to serialize");

        // Ensure the serialized length is correct
        assert_eq!(num_serialized, 8);

        // Ensure the serialized content is correct
        let expected_bytes: [u8; 8] = [
            100_i16.to_le_bytes()[0],
            100_i16.to_le_bytes()[1],
            200_i16.to_le_bytes()[0],
            200_i16.to_le_bytes()[1],
            (-300_i16).to_le_bytes()[0],
            (-300_i16).to_le_bytes()[1],
            (12_i16).to_le_bytes()[0],
            (12_i16).to_le_bytes()[1],
        ];
        assert_eq!(&buffer[..num_serialized], &expected_bytes);

        // Deserialize the data
        let result = postcard::take_from_bytes(&buffer)
            .map(|(value, rest)| (value, buffer.len() - rest.len()))
            .expect("Failed to deserialize");
        let deserialized: Vector4Data<i16> = result.0;
        let count = result.1;

        // Ensure the deserialized content is correct
        assert_eq!(deserialized, accel_data);
        assert_eq!(count, 8);
    }

    #[test]
    fn test_index() {
        let reading = Vector4Data::<u32> {
            a: 1,
            b: 2,
            c: 3,
            d: 42,
        };

        assert_eq!(reading[0], 1);
        assert_eq!(reading[1], 2);
        assert_eq!(reading[2], 3);
        assert_eq!(reading[3], 42);
        assert_eq!(reading.len(), 4);
        assert!(!reading.is_empty());
    }
}

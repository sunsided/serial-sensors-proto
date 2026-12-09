use crate::versions::{Version1, Version1DataFrame};
use crate::{DataFrame, ProtocolVersion, VersionedDataFrame};
use core::ops::Range;
use corncobs::CobsError;
use serde::Serialize;

/// Serializes data and applies byte stuffing.
///
/// ## Errors
/// The function returns an error when serialization failed, or when either serialization
/// or byte stuffing resulted in a buffer overrun.
pub fn serialize<I, V, D>(frame: I, buffer: &mut [u8]) -> Result<Range<usize>, SerializationError>
where
    I: Into<VersionedDataFrame<V, D>>,
    V: ProtocolVersion,
    D: DataFrame + Serialize,
{
    let frame = frame.into();
    let num_serialized = postcard::to_slice(&frame, buffer)?.len();

    // Split the buffer into the source part and the destination part.
    let (source, target) = buffer.split_at_mut(num_serialized);
    debug_assert_eq!(source.len(), num_serialized);

    let length = corncobs::max_encoded_len(num_serialized);
    if length > target.len() {
        return Err(SerializationError::WouldOverflow(num_serialized + length));
    }

    let encoded_length = corncobs::encode_buf(source, target);
    Ok(num_serialized..num_serialized + encoded_length)
}

/// Deserializes data after applying byte un-stuffing.
///
/// Returns the number of bytes read from the buffer
///
/// ## Errors
/// Returns an error when byte un-stuffing failed, e.g. due to a buffer under-run or corrupted data,
/// or when deserialization failed due to unknown wire data.
pub fn deserialize(
    buffer: &mut [u8],
) -> Result<(usize, VersionedDataFrame<Version1, Version1DataFrame>), DeserializationError> {
    // TODO: Ensure that sync recovery actually works.
    let read_length = corncobs::decode_in_place(buffer)?;
    let data = postcard::from_bytes(&buffer[..read_length])?;
    Ok((read_length, data))
}

/// A serialization error.
#[derive(Debug)]
pub enum SerializationError {
    /// A postcard encoding error occurred.
    Encoding(postcard::Error),
    /// Byte stuffing would overflow the provided buffer.
    /// At least the contained amount of bytes is required.
    WouldOverflow(usize),
}

/// A deserialization error.
#[derive(Debug)]
pub enum DeserializationError {
    /// The data buffer was truncated.
    Truncated,
    /// The data was corrupt.
    Corrupt,
    /// Decoding failed.
    Decoding(postcard::Error),
}

impl From<postcard::Error> for SerializationError {
    fn from(value: postcard::Error) -> Self {
        Self::Encoding(value)
    }
}

impl From<CobsError> for DeserializationError {
    fn from(value: CobsError) -> Self {
        match value {
            CobsError::Truncated => DeserializationError::Truncated,
            CobsError::Corrupt => DeserializationError::Corrupt,
        }
    }
}

impl From<postcard::Error> for DeserializationError {
    fn from(value: postcard::Error) -> Self {
        DeserializationError::Decoding(value)
    }
}

impl core::fmt::Display for DeserializationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DeserializationError::Truncated => f.write_str("input truncated"),
            DeserializationError::Corrupt => f.write_str("input corrupt"),
            DeserializationError::Decoding(err) => core::fmt::Display::fmt(&err, f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AccelerometerI16;
    use crate::versions::Version1DataFrame;
    use crate::Vector3Data;

    /// The bytes match what the `bincode` 2.0.0-rc.3 implementation (0.4.0) produced.
    #[test]
    fn test_wire_format_unchanged() {
        let value = AccelerometerI16::new(Vector3Data {
            x: -2,
            y: 0x1314,
            z: 300,
        });
        let frame = Version1DataFrame::new(
            0x0102_0304,
            0x0506,
            0x0708,
            0x090A_0B0C,
            0x0D0E_0F10,
            0x1112,
            value,
        );

        let mut buffer = [0_u8; 64];
        let range = serialize(frame, &mut buffer).unwrap();
        assert_eq!(
            &buffer[range],
            &[
                0x1c, 0x01, 0x04, 0x03, 0x02, 0x01, 0x06, 0x05, 0x08, 0x07, 0x0c, 0x0b, 0x0a, 0x09,
                0x10, 0x0f, 0x0e, 0x0d, 0x12, 0x11, 0x42, 0x04, 0xfe, 0xff, 0x14, 0x13, 0x2c, 0x01,
                0x00
            ]
        );
    }

    #[test]
    fn test_serialize() {
        let value = AccelerometerI16::new(Vector3Data { x: 1, y: -2, z: 3 });
        let frame = Version1DataFrame::new(0, 0, 0, u32::MAX, 12, 0, value);

        // The serialization target buffer.
        let mut buffer = [0_u8; 64];

        let range = serialize(frame, &mut buffer).unwrap();
        assert_eq!(range.len(), 29);

        // The deserialization target buffer.
        let (_read, data) = deserialize(&mut buffer[range]).unwrap();
        assert_eq!(data.version, Version1);
        assert_eq!(data.data.global_sequence, u32::MAX);
        assert_eq!(data.data.sensor_sequence, 12);
        assert_eq!(data.data.sensor_tag, 0);

        let data: AccelerometerI16 = data.try_into().unwrap();
        assert_eq!(data.x, 1);
        assert_eq!(data.y, -2);
        assert_eq!(data.z, 3);
    }
}

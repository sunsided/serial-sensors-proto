//! Provides standard sensor types.

use serde::{Deserialize, Serialize};
use serial_sensors_proto_derive::SensorDataType;

/// System clock frequency in Hz
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SystemClockFrequency(crate::ScalarData<u32>);

/// Acceleration / gravity data, 3×`i16`
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct AccelerometerI16(crate::Vector3Data<i16>);

/// Magnetic field strength data, 3×`i16`.
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct MagnetometerI16(crate::Vector3Data<i16>);

/// Temperature data, 1×`i16`
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TemperatureI16(crate::ScalarData<i16>);

/// Angular acceleration data, 3×`i16`
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct GyroscopeI16(crate::Vector3Data<i16>);

/// Euler angles, 3×`f32`
#[derive(
    SensorDataType, Serialize, Deserialize, Debug, Default, Copy, Clone, PartialEq, PartialOrd,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct EulerAnglesF32(crate::Vector3Data<f32>);

/// Orientation quaternion, 4×`f32`
#[derive(
    SensorDataType, Serialize, Deserialize, Debug, Default, Copy, Clone, PartialEq, PartialOrd,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct OrientationQuaternionF32(crate::Vector4Data<f32>);

/// Heading angle towards magnetic north, 0..360.
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct HeadingI16(crate::ScalarData<i16>);

/// Distance in millimeters, 1×`u16`. [`u16::MAX`] marks "no reading".
#[derive(
    SensorDataType,
    Serialize,
    Deserialize,
    Debug,
    Default,
    Copy,
    Clone,
    Eq,
    PartialEq,
    Ord,
    PartialOrd,
    Hash,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DistanceU16(crate::ScalarData<u16>);

/// An identifier.
#[derive(
    SensorDataType, Serialize, Deserialize, Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Identification(crate::Identifier<64>);

/// Linear value range description.
#[derive(
    SensorDataType, Serialize, Deserialize, Debug, Default, Clone, Eq, PartialEq, Ord, PartialOrd,
)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct LinearRangeInfo(crate::LinearRanges);

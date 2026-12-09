# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - 2026-12-09

[0.5.0]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.5.0
[#12]: https://github.com/sunsided/serial-sensors-proto/issues/12

### Added

- Added the `DistanceU16` sensor type (ID `0x47`, 1×`u16`) for time-of-flight and other ranging
  sensors, in millimeters. `u16::MAX` marks "no reading". ([#12])

### Changed

- Serialization now uses `postcard` and `serde` instead of `bincode`, which is no longer maintained.
  The wire format is unchanged: all numbers stay fixed-width little-endian.
- `SerializationError::BincodeError` and `DeserializationError::BincodeError` are now
  `SerializationError::Encoding` and `DeserializationError::Decoding`, wrapping `postcard::Error`.
- The data types implement `serde::Serialize` and `serde::Deserialize` instead of the `bincode` traits.
- `ProtocolVersion` now requires `Serialize + DeserializeOwned`, and `DataFrame` requires
  `DeserializeOwned`, instead of the `bincode` `Encode` / `Decode` traits.
- The generic data types (`ScalarData<T>`, `Vector2Data<T>`, …) serialize when `T: FixedLe`,
  a new exported trait implemented for all primitive integer and floating-point types.
- The `defmt` feature now uses `defmt` 1.x.
- The MSRV is now Rust 1.88.

## [0.4.0] - 2024-07-05

[0.4.0]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.4.0

### Changed

- The version 1 dataframe is now prefixed with a timestamp.

## [0.3.0] - 2024-07-05

[0.3.0]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.3.0

### Added

- Types, where possible, now implement `Ord`, `PartialOrd` and `Hash`.
- Added the `SensorId` type.
- Added the `Identification` and `LinearRanges` types for self-describing sensors.

## [0.2.3] - 2024-07-03

[0.2.3]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.2.3

### Added

- Adds `From<F> for S` with fundamental types and sensor types.

## [0.2.2] - 2024-07-03

[0.2.2]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.2.2

### Fixed

- Exposes the missing `Version1DataFrame`.

## [0.2.1] - 2024-07-03

[0.2.1]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.2.1

### Fixed

- Fixed `micromath` and `quaternion` feature gates.

## [0.2.0] - 2024-07-03

[0.2.0]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.2.0

### Added

- Added support for `micromath` types.
- Added `Index` and `IndexMut` support for fundamental types.
- Added `new` constructors for the fundamental types.
- Added destructuring into tuples and vectors for fundamental types.
- Added construction from tuples and vectors for fundamental types.
- Added `defmt` support.

### Internal

- Now using [uniform-array-derive](https://crates.io/crates/uniform-array-derive) to implement array-like
  behavior of fundamental types on `unsafe` crate feature.

### Changed

- The fundamental types (`ScalarData`, `Vector3Data`, ...) were made more easily accessible.

## [0.1.0] - 2024-07-03

[0.1.0]: https://github.com/sunsided/serial-sensors-proto/releases/tag/v0.1.0

### Added

- Initial release.

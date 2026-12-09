use crate::{DataFrame, VersionedDataFrame};

macro_rules! impl_version {
    ($comment:literal, $type:tt, $version:literal) => {
        #[doc = $comment]
        #[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        pub struct $type;

        impl $type {
            /// Wraps the specified [`VersionedDataFrame`](VersionedDataFrame).
            pub const fn frame<D>(data: D) -> VersionedDataFrame<$type, D>
            where
                D: DataFrame,
            {
                VersionedDataFrame {
                    version: Self,
                    data,
                }
            }
        }

        impl<D> From<D> for VersionedDataFrame<$type, D>
        where
            D: DataFrame,
        {
            fn from(value: D) -> VersionedDataFrame<$type, D> {
                $type::frame(value)
            }
        }

        impl $crate::ProtocolVersion for $type {
            const VERSION: usize = $version;
        }

        impl serde::Serialize for $type {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serde::Serialize::serialize(&($version as u8), serializer)
            }
        }

        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let version: u8 = serde::Deserialize::deserialize(deserializer)?;
                if version == $version {
                    Ok(Self)
                } else {
                    Err(serde::de::Error::custom("invalid version"))
                }
            }
        }
    };
}

impl_version!("Protocol version 1.", Version1, 1);

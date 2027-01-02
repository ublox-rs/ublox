#[cfg(feature = "serde")]
use super::SerializeUbxPacketFields;
#[cfg(feature = "serde")]
use crate::serde::ser::SerializeMap;

use crate::ubx_packets::types::{PositionLLA, ToLLA};
use crate::{error::ParserError, UbxPacketMeta};
use ublox_derive::ubx_packet_recv;

/// High Precision Geodetic Position Solution
#[ubx_packet_recv]
#[ubx(class = 0x01, id = 0x14, fixed_payload_len = 36)]
struct NavHpPosLlh {
    /// Message version (0 for protocol version 27)
    version: u8,

    reserved1: [u8; 2],

    #[ubx(map_type = flags::NavHpPosLlhFlags)]
    flags: u8,

    /// GPS Millisecond Time of Week
    itow: u32,

    /// Longitude (deg)
    #[ubx(map_type = f64, scale = 1e-7, alias = lon_degrees)]
    lon: i32,

    /// Latitude (deg)
    #[ubx(map_type = f64, scale = 1e-7, alias = lat_degrees)]
    lat: i32,

    /// Height above Ellipsoid [m]
    #[ubx(map_type = f64, scale = 1e-3)]
    height_meters: i32,

    /// Height above mean sea level [m]
    #[ubx(map_type = f64, scale = 1e-3)]
    height_msl: i32,

    /// High precision component of longitude
    /// Must be in the range -99..+99
    /// Precise longitude in deg * 1e-7 = lon + (lonHp * 1e-2)
    #[ubx(map_type = f64, scale = 1e-9, alias = lon_hp_degrees)]
    lon_hp: i8,

    /// High precision component of latitude
    /// Must be in the range -99..+99
    /// Precise latitude in deg * 1e-7 = lat + (latHp * 1e-2)
    #[ubx(map_type = f64, scale = 1e-9, alias = lat_hp_degrees)]
    lat_hp: i8,

    /// High precision component of height above ellipsoid [m]
    /// Must be in the range -9..+9 (0.1 mm)
    /// Precise height in mm = height + (heightHp * 0.1)
    #[ubx(map_type = f64, scale = 1e-4)]
    height_hp_meters: i8,

    /// High precision component of height above mean sea level [m]
    /// Must be in range -9..+9 (0.1 mm)
    /// Precise height in mm = hMSL + (hMSLHp * 0.1)
    #[ubx(map_type = f64, scale = 1e-4)]
    height_hp_msl: i8,

    /// Horizontal accuracy estimate (mm)
    #[ubx(map_type = f64, scale = 1e-1)]
    horizontal_accuracy: u32,

    /// Vertical accuracy estimate (mm)
    #[ubx(map_type = f64, scale = 1e-1)]
    vertical_accuracy: u32,
}

#[cfg(not(any(
    feature = "ubx_proto27",
    feature = "ubx_proto31",
    feature = "ubx_proto33",
)))]
pub(crate) mod flags {
    #[derive(Debug, Clone, Copy)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct NavHpPosLlhFlags {}

    impl From<u8> for NavHpPosLlhFlags {
        fn from(_val: u8) -> Self {
            Self {}
        }
    }
}

#[cfg(any(
    feature = "ubx_proto27",
    feature = "ubx_proto31",
    feature = "ubx_proto33",
))]
pub(crate) mod flags {
    #[derive(Debug, Clone, Copy)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct NavHpPosLlhFlags {
        invalid_llh: bool,
    }

    impl NavHpPosLlhFlags {
        /// 1 = Invalid lon, lat, height, hMSL, lonHp, latHp, heightHp and hMSLHp
        pub fn invalid_llh(&self) -> bool {
            self.invalid_llh
        }
    }

    impl From<u8> for NavHpPosLlhFlags {
        fn from(val: u8) -> Self {
            let invalid = val & 0x01 == 1;
            Self {
                invalid_llh: invalid,
            }
        }
    }
}

macro_rules! impl_to_lla {
    ($type:ty) => {
        impl ToLLA for $type {
            fn to_lla(&self) -> PositionLLA {
                PositionLLA {
                    lon: self.lon_degrees() + self.lon_hp_degrees(),
                    lat: self.lat_degrees() + self.lat_hp_degrees(),
                    alt: self.height_msl() + self.height_hp_msl(),
                }
            }
        }
    };
}

impl_to_lla!(NavHpPosLlhRef<'_>);
impl_to_lla!(NavHpPosLlhOwned);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_precision_height_is_in_meters() {
        let mut payload = [0u8; 36];
        // height = 1000 mm, hMSL = 2000 mm
        payload[16..20].copy_from_slice(&1000i32.to_le_bytes());
        payload[20..24].copy_from_slice(&2000i32.to_le_bytes());
        // heightHp = 5, hMSLHp = -3, in 0.1 mm
        payload[26] = 5i8 as u8;
        payload[27] = -3i8 as u8;

        assert_eq!(Ok(()), <NavHpPosLlhRef>::validate(&payload));
        let packet = NavHpPosLlhRef(&payload);

        assert!((packet.height_meters() + packet.height_hp_meters() - 1.0005).abs() < 1e-9);
        assert!((packet.height_msl() + packet.height_hp_msl() - 1.9997).abs() < 1e-9);
        assert!((packet.to_lla().alt - 1.9997).abs() < 1e-9);
    }
}

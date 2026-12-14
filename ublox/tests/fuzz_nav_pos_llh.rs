//! A proptest generator for U-Blox NAV-POSLLH messages.
//!
//! This module provides a `proptest` strategy to generate byte-level
//! UBX frames containing a NAV-POSLLH message. The generated data is
//! structurally correct, including sync words, class/ID, length,
//! a randomized valid payload, and a correct checksum.
//!
//! The payload layout is identical for all protocol versions (28 bytes).

use byteorder::{LittleEndian, WriteBytesExt};
use proptest::prelude::*;
use ublox::{ParserBuilder, UbxPacket};

mod common;
use common::build_ubx_frame;

/// Represents the payload of a UBX-NAV-POSLLH message.
///
/// The fields are ordered as they appear in the u-blox documentation.
/// This struct makes it easy for proptest to generate and shrink
/// meaningful values for each field before they are serialized into bytes.
///
/// NAV-POSLLH payload is 28 bytes for all protocol versions.
#[derive(Debug, Clone)]
pub struct NavPosLlhPayload {
    pub itow: u32,   // GPS time of week of navigation solution [ms]
    pub lon: i32,    // Longitude [1e-7 degrees]
    pub lat: i32,    // Latitude [1e-7 degrees]
    pub height: i32, // Height above ellipsoid [1e-3 meters]
    pub h_msl: i32,  // Height above mean sea level [1e-3 meters]
    pub h_acc: u32,  // Horizontal accuracy estimate [1e-3 meters]
    pub v_acc: u32,  // Vertical accuracy estimate [1e-3 meters]
}

impl NavPosLlhPayload {
    /// Serializes the NavPosLlhPayload into a 28-byte vector.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut wtr = Vec::with_capacity(28);
        wtr.write_u32::<LittleEndian>(self.itow).unwrap();
        wtr.write_i32::<LittleEndian>(self.lon).unwrap();
        wtr.write_i32::<LittleEndian>(self.lat).unwrap();
        wtr.write_i32::<LittleEndian>(self.height).unwrap();
        wtr.write_i32::<LittleEndian>(self.h_msl).unwrap();
        wtr.write_u32::<LittleEndian>(self.h_acc).unwrap();
        wtr.write_u32::<LittleEndian>(self.v_acc).unwrap();
        wtr
    }
}

/// A proptest strategy for generating a `NavPosLlhPayload` struct.
fn nav_pos_llh_payload_strategy() -> impl Strategy<Value = NavPosLlhPayload> {
    (
        any::<u32>(), // itow
        any::<i32>(), // lon [1e-7 degrees]
        any::<i32>(), // lat [1e-7 degrees]
        any::<i32>(), // height above ellipsoid [1e-3 meters]
        any::<i32>(), // height above MSL [1e-3 meters]
        any::<u32>(), // h_acc [1e-3 meters]
        any::<u32>(), // v_acc [1e-3 meters]
    )
        .prop_map(
            |(itow, lon, lat, height, h_msl, h_acc, v_acc)| NavPosLlhPayload {
                itow,
                lon,
                lat,
                height,
                h_msl,
                h_acc,
                v_acc,
            },
        )
}

/// A proptest strategy that generates a complete, valid UBX frame
/// containing a NAV-POSLLH message, along with the source payload struct.
///
/// This is the main strategy to use in tests. It returns a tuple of
/// `(NavPosLlhPayload, Vec<u8>)`.
pub fn ubx_nav_pos_llh_frame_strategy() -> impl Strategy<Value = (NavPosLlhPayload, Vec<u8>)> {
    nav_pos_llh_payload_strategy().prop_map(|payload_struct| {
        let payload = payload_struct.to_bytes();

        let final_frame = build_ubx_frame(0x01, 0x02, &payload);

        (payload_struct, final_frame)
    })
}

// Proptest will run this test case many times with different generated frames.
#[cfg(feature = "ubx_proto14")]
proptest! {
    #[test]
    fn test_parser_proto14_with_generated_nav_pos_llh_frames((expected, frame) in ubx_nav_pos_llh_frame_strategy()) {
        use ublox::proto14::{PacketRef, Proto14};

        let mut parser = ParserBuilder::new().with_protocol::<Proto14>().with_fixed_buffer::<1024>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto14(PacketRef::NavPosLlh(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-POSLLH valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.lon_degrees_raw(), expected.lon);
        prop_assert_eq!(p.lat_degrees_raw(), expected.lat);
        prop_assert_eq!(p.height_meters_raw(), expected.height);
        prop_assert_eq!(p.height_msl_raw(), expected.h_msl);
        prop_assert_eq!(p.h_ack_raw(), expected.h_acc);
        prop_assert_eq!(p.v_acc_raw(), expected.v_acc);
    }
}

#[cfg(feature = "ubx_proto23")]
proptest! {
    #[test]
    fn test_parser_proto23_with_generated_nav_pos_llh_frames((expected, frame) in ubx_nav_pos_llh_frame_strategy()) {
        use ublox::proto23::{PacketRef, Proto23};

        let mut parser = ParserBuilder::new().with_protocol::<Proto23>().with_fixed_buffer::<1024>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto23(PacketRef::NavPosLlh(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-POSLLH valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.lon_degrees_raw(), expected.lon);
        prop_assert_eq!(p.lat_degrees_raw(), expected.lat);
        prop_assert_eq!(p.height_meters_raw(), expected.height);
        prop_assert_eq!(p.height_msl_raw(), expected.h_msl);
        prop_assert_eq!(p.h_ack_raw(), expected.h_acc);
        prop_assert_eq!(p.v_acc_raw(), expected.v_acc);
    }
}

#[cfg(feature = "ubx_proto27")]
proptest! {
    #[test]
    fn test_parser_proto27_with_generated_nav_pos_llh_frames((expected, frame) in ubx_nav_pos_llh_frame_strategy()) {
        use ublox::proto27::{PacketRef, Proto27};

        let mut parser = ParserBuilder::new().with_protocol::<Proto27>().with_fixed_buffer::<1024>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto27(PacketRef::NavPosLlh(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-POSLLH valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.lon_degrees_raw(), expected.lon);
        prop_assert_eq!(p.lat_degrees_raw(), expected.lat);
        prop_assert_eq!(p.height_meters_raw(), expected.height);
        prop_assert_eq!(p.height_msl_raw(), expected.h_msl);
        prop_assert_eq!(p.h_ack_raw(), expected.h_acc);
        prop_assert_eq!(p.v_acc_raw(), expected.v_acc);
    }
}

#[cfg(feature = "ubx_proto31")]
proptest! {
    #[test]
    fn test_parser_proto31_with_generated_nav_pos_llh_frames((expected, frame) in ubx_nav_pos_llh_frame_strategy()) {
        use ublox::proto31::{PacketRef, Proto31};

        let mut parser = ParserBuilder::new().with_protocol::<Proto31>().with_fixed_buffer::<1024>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto31(PacketRef::NavPosLlh(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-POSLLH valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.lon_degrees_raw(), expected.lon);
        prop_assert_eq!(p.lat_degrees_raw(), expected.lat);
        prop_assert_eq!(p.height_meters_raw(), expected.height);
        prop_assert_eq!(p.height_msl_raw(), expected.h_msl);
        prop_assert_eq!(p.h_ack_raw(), expected.h_acc);
        prop_assert_eq!(p.v_acc_raw(), expected.v_acc);
    }
}

#[cfg(feature = "ubx_proto33")]
proptest! {
    #[test]
    fn test_parser_proto33_with_generated_nav_pos_llh_frames((expected, frame) in ubx_nav_pos_llh_frame_strategy()) {
        use ublox::proto33::{PacketRef, Proto33};

        let mut parser = ParserBuilder::new().with_protocol::<Proto33>().with_fixed_buffer::<1024>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto33(PacketRef::NavPosLlh(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-POSLLH valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.lon_degrees_raw(), expected.lon);
        prop_assert_eq!(p.lat_degrees_raw(), expected.lat);
        prop_assert_eq!(p.height_meters_raw(), expected.height);
        prop_assert_eq!(p.height_msl_raw(), expected.h_msl);
        prop_assert_eq!(p.h_ack_raw(), expected.h_acc);
        prop_assert_eq!(p.v_acc_raw(), expected.v_acc);
    }
}

//! A proptest generator for U-Blox NAV-SAT messages.
//!
//! This module provides a `proptest` strategy to generate byte-level
//! UBX frames containing a NAV-SAT message. The generated data is
//! structurally correct, including sync words, class/ID, length,
//! a randomized valid payload, and a correct checksum.
//!
//! NAV-SAT is a variable-length message: an 8-byte header followed by
//! one 12-byte cell per satellite in view. The payload length is kept
//! a multiple of 12 as required by the packet's field validator.

use byteorder::{LittleEndian, WriteBytesExt};
use proptest::prelude::*;
use ublox::{ParserBuilder, UbxPacket};

mod common;
use common::build_ubx_frame;

/// One satellite cell of a UBX-NAV-SAT message (12 bytes).
#[derive(Debug, Clone, Copy)]
pub struct NavSatSv {
    pub gnss_id: u8, // GNSS ID
    pub sv_id: u8,   // Satellite ID
    pub cno: u8,     // Carrier-to-noise density ratio [dBm]
    pub elev: i8,    // Elevation [degrees]
    pub azim: i16,   // Azimuth [degrees]
    pub pr_res: i16, // Pseudo-range residual [m]
    pub flags: u32,  // Signal quality flags
}

impl NavSatSv {
    /// Serializes the satellite cell into a 12-byte vector.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut wtr = Vec::with_capacity(12);
        wtr.write_u8(self.gnss_id).unwrap();
        wtr.write_u8(self.sv_id).unwrap();
        wtr.write_u8(self.cno).unwrap();
        wtr.write_i8(self.elev).unwrap();
        wtr.write_i16::<LittleEndian>(self.azim).unwrap();
        wtr.write_i16::<LittleEndian>(self.pr_res).unwrap();
        wtr.write_u32::<LittleEndian>(self.flags).unwrap();
        wtr
    }
}

/// Represents the payload of a UBX-NAV-SAT message.
///
/// The fields are ordered as they appear in the u-blox documentation.
/// `num_svs` is always kept consistent with the number of generated
/// satellite cells.
#[derive(Debug, Clone)]
pub struct NavSatPayload {
    pub itow: u32,          // GPS time of week of navigation solution [ms]
    pub version: u8,        // Message version
    pub num_svs: u8,        // Number of satellites
    pub reserved: [u8; 2],  // Reserved
    pub svs: Vec<NavSatSv>, // Satellite cells, in transmission order
}

impl NavSatPayload {
    /// Serializes the payload into a byte vector: 8 header bytes plus
    /// 12 bytes per satellite cell.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut wtr = Vec::with_capacity(8 + 12 * self.svs.len());
        wtr.write_u32::<LittleEndian>(self.itow).unwrap();
        wtr.write_u8(self.version).unwrap();
        wtr.write_u8(self.num_svs).unwrap();
        wtr.extend_from_slice(&self.reserved);
        for sv in &self.svs {
            wtr.extend_from_slice(&sv.to_bytes());
        }
        wtr
    }
}

/// A proptest strategy for generating a single 12-byte satellite cell.
fn nav_sat_sv_strategy() -> impl Strategy<Value = NavSatSv> {
    (
        any::<u8>(),  // gnss_id
        any::<u8>(),  // sv_id
        any::<u8>(),  // cno
        any::<i8>(),  // elev
        any::<i16>(), // azim
        any::<i16>(), // pr_res
        any::<u32>(), // flags
    )
        .prop_map(
            |(gnss_id, sv_id, cno, elev, azim, pr_res, flags)| NavSatSv {
                gnss_id,
                sv_id,
                cno,
                elev,
                azim,
                pr_res,
                flags,
            },
        )
}

/// A proptest strategy for generating a `NavSatPayload` struct.
///
/// Up to 32 satellite cells are generated; `num_svs` always matches
/// the generated cell count.
fn nav_sat_payload_strategy() -> impl Strategy<Value = NavSatPayload> {
    (
        any::<u32>(),     // itow
        any::<u8>(),      // version
        any::<[u8; 2]>(), // reserved
        proptest::collection::vec(nav_sat_sv_strategy(), 0..=32),
    )
        .prop_map(|(itow, version, reserved, svs)| NavSatPayload {
            itow,
            version,
            num_svs: svs.len() as u8,
            reserved,
            svs,
        })
}

/// A proptest strategy that generates a complete, valid UBX frame
/// containing a NAV-SAT message, along with the source payload struct.
///
/// This is the main strategy to use in tests. It returns a tuple of
/// `(NavSatPayload, Vec<u8>)`.
pub fn ubx_nav_sat_frame_strategy() -> impl Strategy<Value = (NavSatPayload, Vec<u8>)> {
    nav_sat_payload_strategy().prop_map(|payload_struct| {
        let payload = payload_struct.to_bytes();

        let final_frame = build_ubx_frame(0x01, 0x35, &payload);

        (payload_struct, final_frame)
    })
}

// Proptest will run this test case many times with different generated frames.
#[cfg(feature = "ubx_proto14")]
proptest! {
    #[test]
    fn test_parser_proto14_with_generated_nav_sat_frames((expected, frame) in ubx_nav_sat_frame_strategy()) {
        use ublox::proto14::{PacketRef, Proto14};

        let mut parser = ParserBuilder::new().with_protocol::<Proto14>().with_fixed_buffer::<2048>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto14(PacketRef::NavSat(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-SAT valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.version(), expected.version);
        prop_assert_eq!(p.num_svs(), expected.num_svs);
        prop_assert_eq!(p.reserved(), expected.reserved.as_slice());

        let parsed_svs: Vec<_> = p.svs().collect();
        prop_assert_eq!(parsed_svs.len(), expected.svs.len());
        for (parsed, expected_sv) in parsed_svs.iter().zip(expected.svs.iter()) {
            prop_assert_eq!(parsed.gnss_id(), expected_sv.gnss_id);
            prop_assert_eq!(parsed.sv_id(), expected_sv.sv_id);
            prop_assert_eq!(parsed.cno(), expected_sv.cno);
            prop_assert_eq!(parsed.elev(), expected_sv.elev);
            prop_assert_eq!(parsed.azim(), expected_sv.azim);
            prop_assert_eq!(parsed.pr_res(), expected_sv.pr_res);
            prop_assert_eq!(parsed.flags_raw(), expected_sv.flags);
        }
    }
}

#[cfg(feature = "ubx_proto23")]
proptest! {
    #[test]
    fn test_parser_proto23_with_generated_nav_sat_frames((expected, frame) in ubx_nav_sat_frame_strategy()) {
        use ublox::proto23::{PacketRef, Proto23};

        let mut parser = ParserBuilder::new().with_protocol::<Proto23>().with_fixed_buffer::<2048>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto23(PacketRef::NavSat(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-SAT valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.version(), expected.version);
        prop_assert_eq!(p.num_svs(), expected.num_svs);
        prop_assert_eq!(p.reserved(), expected.reserved.as_slice());

        let parsed_svs: Vec<_> = p.svs().collect();
        prop_assert_eq!(parsed_svs.len(), expected.svs.len());
        for (parsed, expected_sv) in parsed_svs.iter().zip(expected.svs.iter()) {
            prop_assert_eq!(parsed.gnss_id(), expected_sv.gnss_id);
            prop_assert_eq!(parsed.sv_id(), expected_sv.sv_id);
            prop_assert_eq!(parsed.cno(), expected_sv.cno);
            prop_assert_eq!(parsed.elev(), expected_sv.elev);
            prop_assert_eq!(parsed.azim(), expected_sv.azim);
            prop_assert_eq!(parsed.pr_res(), expected_sv.pr_res);
            prop_assert_eq!(parsed.flags_raw(), expected_sv.flags);
        }
    }
}

#[cfg(feature = "ubx_proto27")]
proptest! {
    #[test]
    fn test_parser_proto27_with_generated_nav_sat_frames((expected, frame) in ubx_nav_sat_frame_strategy()) {
        use ublox::proto27::{PacketRef, Proto27};

        let mut parser = ParserBuilder::new().with_protocol::<Proto27>().with_fixed_buffer::<2048>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto27(PacketRef::NavSat(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-SAT valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.version(), expected.version);
        prop_assert_eq!(p.num_svs(), expected.num_svs);
        prop_assert_eq!(p.reserved(), expected.reserved.as_slice());

        let parsed_svs: Vec<_> = p.svs().collect();
        prop_assert_eq!(parsed_svs.len(), expected.svs.len());
        for (parsed, expected_sv) in parsed_svs.iter().zip(expected.svs.iter()) {
            prop_assert_eq!(parsed.gnss_id(), expected_sv.gnss_id);
            prop_assert_eq!(parsed.sv_id(), expected_sv.sv_id);
            prop_assert_eq!(parsed.cno(), expected_sv.cno);
            prop_assert_eq!(parsed.elev(), expected_sv.elev);
            prop_assert_eq!(parsed.azim(), expected_sv.azim);
            prop_assert_eq!(parsed.pr_res(), expected_sv.pr_res);
            prop_assert_eq!(parsed.flags_raw(), expected_sv.flags);
        }
    }
}

#[cfg(feature = "ubx_proto31")]
proptest! {
    #[test]
    fn test_parser_proto31_with_generated_nav_sat_frames((expected, frame) in ubx_nav_sat_frame_strategy()) {
        use ublox::proto31::{PacketRef, Proto31};

        let mut parser = ParserBuilder::new().with_protocol::<Proto31>().with_fixed_buffer::<2048>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto31(PacketRef::NavSat(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-SAT valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.version(), expected.version);
        prop_assert_eq!(p.num_svs(), expected.num_svs);
        prop_assert_eq!(p.reserved(), expected.reserved.as_slice());

        let parsed_svs: Vec<_> = p.svs().collect();
        prop_assert_eq!(parsed_svs.len(), expected.svs.len());
        for (parsed, expected_sv) in parsed_svs.iter().zip(expected.svs.iter()) {
            prop_assert_eq!(parsed.gnss_id(), expected_sv.gnss_id);
            prop_assert_eq!(parsed.sv_id(), expected_sv.sv_id);
            prop_assert_eq!(parsed.cno(), expected_sv.cno);
            prop_assert_eq!(parsed.elev(), expected_sv.elev);
            prop_assert_eq!(parsed.azim(), expected_sv.azim);
            prop_assert_eq!(parsed.pr_res(), expected_sv.pr_res);
            prop_assert_eq!(parsed.flags_raw(), expected_sv.flags);
        }
    }
}

#[cfg(feature = "ubx_proto33")]
proptest! {
    #[test]
    fn test_parser_proto33_with_generated_nav_sat_frames((expected, frame) in ubx_nav_sat_frame_strategy()) {
        use ublox::proto33::{PacketRef, Proto33};

        let mut parser = ParserBuilder::new().with_protocol::<Proto33>().with_fixed_buffer::<2048>();
        let mut it = parser.consume_ubx(&frame);

        let Some(Ok(UbxPacket::Proto33(PacketRef::NavSat(p)))) = it.next() else {
            panic!("Parser failed to parse a NAV-SAT valid packet");
        };

        prop_assert_eq!(p.itow(), expected.itow);
        prop_assert_eq!(p.version(), expected.version);
        prop_assert_eq!(p.num_svs(), expected.num_svs);
        prop_assert_eq!(p.reserved(), expected.reserved.as_slice());

        let parsed_svs: Vec<_> = p.svs().collect();
        prop_assert_eq!(parsed_svs.len(), expected.svs.len());
        for (parsed, expected_sv) in parsed_svs.iter().zip(expected.svs.iter()) {
            prop_assert_eq!(parsed.gnss_id(), expected_sv.gnss_id);
            prop_assert_eq!(parsed.sv_id(), expected_sv.sv_id);
            prop_assert_eq!(parsed.cno(), expected_sv.cno);
            prop_assert_eq!(parsed.elev(), expected_sv.elev);
            prop_assert_eq!(parsed.azim(), expected_sv.azim);
            prop_assert_eq!(parsed.pr_res(), expected_sv.pr_res);
            prop_assert_eq!(parsed.flags_raw(), expected_sv.flags);
        }
    }
}

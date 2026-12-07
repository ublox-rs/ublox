#[allow(unused_imports, reason = "It is only unused in some feature sets")]
use crate::FieldIter;
#[cfg(feature = "serde")]
use {super::SerializeUbxPacketFields, crate::serde::ser::SerializeMap};

#[cfg(feature = "sfrbx-gps-lnav")]
use gnss_protos::gps::lnav::{
    GpsQzssLnavSubfDecoder, GpsQzssLnavSubframe, GPS_LNAV_SUBFRAME_WORDS, GPS_LNAV_WORD_BITS,
};

#[cfg(feature = "sfrbx-gps-lnav")]
const SFRBX_GPS_LNAV_WORD_MASK: u32 = 0x3FFF_FFFF;

use crate::{error::ParserError, UbxPacketMeta};
use ublox_derive::ubx_packet_recv;

// #[cfg(feature = "sfrbx-gps-lnav")]
// use num_traits::ToBytes;

/// Raw navigation messages wrapped as RXM-SFRBX messages.
/// We provide interpretation methods for some of the underlying protocols,
/// for direct exploitation.
#[ubx_packet_recv]
#[ubx(class = 0x02, id = 0x13, max_payload_len = 72)]
struct RxmSfrbx {
    /// GNSS identifier
    gnss_id: u8,

    /// Satellite identifier
    sv_id: u8,

    /// Reserved
    reserved1: u8,

    /// Only used for GLonass: this is the frequency slot +7
    freq_id: u8,

    /// Number of data words
    num_words: u8,

    /// Reserved
    reserved2: u8,

    /// Message version
    version: u8,

    /// Reserved
    reserved3: u8,

    /// Data words
    #[ubx(
        map_type = DwrdIter,
        from = DwrdIter::new,
        is_valid = DwrdIter::is_valid,
        may_fail,
    )]
    dwrd: [u8; 0],
}

#[derive(Debug, Clone)]
pub struct DwrdIter<'a>(core::slice::ChunksExact<'a, u8>);

impl<'a> DwrdIter<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        DwrdIter(bytes.chunks_exact(4))
    }

    fn is_valid(bytes: &[u8]) -> bool {
        bytes.len().is_multiple_of(4)
    }
}

impl core::iter::Iterator for DwrdIter<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.0
            .next()
            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
    }
}

/// All known [RxmSfrbxInterpretation]s, which are gated under specific
/// protocol support.
#[derive(Debug, Clone)]
pub enum RxmSfrbxInterpretation {
    /// GPS or QZSS L1 C/A [GpsQzssLnavSubframe]
    #[cfg(feature = "sfrbx-gps-lnav")]
    GpsQzssLnavSubf(GpsQzssLnavSubframe),
}

impl RxmSfrbxRef<'_> {
    /// Try to interpret the RXM-SFRBX inner frame (when supported/known).
    pub fn interpret(&self) -> Option<RxmSfrbxInterpretation> {
        // interpretation is GNSS dependent
        match self.gnss_id() {
            // GPS and QZSS subframe (UBX-M8 etc.. p50): 10 words, 6s period
            0 | 5 => {
                #[cfg(feature = "sfrbx-gps-lnav")]
                {
                    let sbf = self.to_gps_qzss_lnav_subf()?;
                    Some(RxmSfrbxInterpretation::GpsQzssLnavSubf(sbf))
                }
                #[cfg(not(feature = "sfrbx-gps-lnav"))]
                {
                    None
                }
            },
            // Galileo E1OS I-NAV (UBX-M8 etc.. p50): 8 words, 2s period
            2 => {
                // Galileo: TODO
                None
            },
            _ => {
                // either not supported or not applicable
                None
            },
        }
    }

    /// Tries to interpret a [GpsQzssLnavSubframe] from bytes wrapped as UBX-SFRBX message.
    /// Correct signal and satellite identification must have taken place before hand.
    #[cfg(feature = "sfrbx-gps-lnav")]
    fn to_gps_qzss_lnav_subf(&self) -> Option<GpsQzssLnavSubframe> {
        // Although unecessary & pointless, this re-verifies the parity bits.
        // The UBlox ASIC would not consider frames received with invalid parity.
        let mut decoder = GpsQzssLnavSubfDecoder::default();

        let mut num_words = 0;
        let mut previous = 0;
        let mut subframe = None;

        for word in self.dwrd().take(GPS_LNAV_SUBFRAME_WORDS) {
            num_words += 1;

            let word = word & SFRBX_GPS_LNAV_WORD_MASK;

            let on_air = if previous & 0x1 == 0x1 {
                !word & SFRBX_GPS_LNAV_WORD_MASK
            } else {
                word
            };

            previous = on_air;

            for bit in (0..GPS_LNAV_WORD_BITS).rev() {
                if let Some(decoded) = decoder.push_bit((on_air >> bit) & 0x1 == 1) {
                    subframe = Some(decoded);
                }
            }
        }

        if num_words < GPS_LNAV_SUBFRAME_WORDS {
            return None;
        }

        subframe
    }
}

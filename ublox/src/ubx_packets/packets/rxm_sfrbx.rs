#[allow(unused_imports, reason = "It is only unused in some feature sets")]
use crate::FieldIter;
#[cfg(feature = "serde")]
use {super::SerializeUbxPacketFields, crate::serde::ser::SerializeMap};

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

#[cfg(feature = "sfrbx-gps-lnav")]
use gnss_protos::gps::lnav::{GpsQzssLnavSubfDecoder, GpsQzssLnavSubframe};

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
        // requires 8x32 bit allocation:
        // the only option to avoid this allocation is to propose a propre decoder.
        // RXMSFRBX also swapped the GPS/QZSS message endianness.. so we take care of that.
        let bytes: Vec<u8> = self.dwrd().flat_map(u32::to_be_bytes).collect();

        // it is not possible to run parity verification
        // on the bytes provided by RXM-SFRBX messages,
        // due to have shifted and the Parity verification cannot run on GPS/QZSS L1 UBX SFRBX
        // because the UBX firmware shifted and stripped some of the information.
        // This verification is also pointless because the ASIC firmware would
        // not consider nor publish frames that came with invalid parity bits.
        let mut decoder = GpsQzssLnavSubfDecoder::default().without_parity_verification();

        let (_, subf) = decoder.decode(&bytes, 0);
        let subf = subf?;

        Some(subf)
    }
}

use bitflags::bitflags;

use crate::{ubx_checksum, MemWriter, MemWriterError, UbxPacketCreator, UbxPacketMeta};

use ublox_derive::{ubx_extend_bitflags, ubx_packet_send};

/// Request a power management related task of the receiver
#[ubx_packet_send]
#[ubx(class = 0x02, id = 0x41, fixed_payload_len = 8)]
pub struct RxmPmreq {
    /// Duration of the requested task in ms, set zero to infinite
    /// duration
    duration_ms: u32,

    /// Task flags. See [RxmPmreqFlags]
    #[ubx(map_type = RxmPmreqFlags)]
    flags: u32,
}

#[ubx_extend_bitflags]
#[ubx(from, into_raw, rest_reserved)]
bitflags! {
    pub struct RxmPmreqFlags: u32 {
        /// The receiver goes into backup mode for a time period
        const BACKUP = 0x02;
    }
}

/// Request a power management related task of the receiver (16-byte version `0x00`)
///
/// Supported on UBX protocol versions 18+ (e.g. protocols 18, 23, 27, 31, 33, 34, and 52;
/// u-blox M8 FW 3.01+, M9, F9, M10, and F10 receivers).
#[ubx_packet_send]
#[ubx(
    class = 0x02,
    id = 0x41,
    fixed_payload_len = 16,
    flags = "default_for_builder"
)]
pub struct RxmPmreqV0 {
    /// Message version (`0x00` for this version)
    version: u8,

    /// Reserved
    reserved0: [u8; 3],

    /// Duration of the requested task in ms, set zero for infinite duration
    duration_ms: u32,

    /// Task flags. See [`RxmPmreqV0Flags`]
    #[ubx(map_type = RxmPmreqV0Flags)]
    flags: u32,

    /// Configure pins to wakeup the receiver. See [`RxmPmreqWakeupSources`]
    #[ubx(map_type = RxmPmreqWakeupSources)]
    wakeup_sources: u32,
}

impl RxmPmreqV0Builder {
    /// Create a new 16-byte UBX-RXM-PMREQ (version `0x00`) builder
    pub const fn new(
        duration_ms: u32,
        flags: RxmPmreqV0Flags,
        wakeup_sources: RxmPmreqWakeupSources,
    ) -> Self {
        Self {
            version: 0x00,
            reserved0: [0; 3],
            duration_ms,
            flags,
            wakeup_sources,
        }
    }
}

#[ubx_extend_bitflags]
#[ubx(into_raw, rest_reserved)]
bitflags! {
    /// Task flags for [`RxmPmreqV0`] (16-byte version `0x00`)
    #[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RxmPmreqV0Flags: u32 {
        /// The receiver goes into backup mode for a time period defined by duration
        const BACKUP = 0x02;
        /// Force receiver into backup mode even if USB is connected (disables the USB interface)
        const FORCE = 0x04;
    }
}

#[ubx_extend_bitflags]
#[ubx(into_raw, rest_reserved)]
bitflags! {
    /// Wakeup sources for [`RxmPmreqV0`]
    ///
    /// The receiver wakes up if a rising or falling edge occurs on any enabled pin.
    #[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RxmPmreqWakeupSources: u32 {
        /// Wakeup on UART RX pin
        const UARTRX = 0x08;
        /// Wakeup on EXTINT0 pin
        const EXTINT0 = 0x20;
        /// Wakeup on EXTINT1 pin
        const EXTINT1 = 0x40;
        /// Wakeup on SPI CS pin
        const SPICS = 0x80;
    }
}

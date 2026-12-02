//! MON-SYS: Current System Performance Information
//!
//! Reports the receiver's CPU, memory and I/O load, its run time since the last start, its
//! notice, warning and error counts, and its temperature.

#[cfg(feature = "serde")]
use super::SerializeUbxPacketFields;
#[cfg(feature = "serde")]
use crate::serde::ser::SerializeMap;

#[allow(unused_imports, reason = "It is only unused in some feature sets")]
use crate::FieldIter;
use crate::{error::ParserError, UbxPacketMeta};
use ublox_derive::ubx_packet_recv;

/// Current system performance information
#[ubx_packet_recv]
#[ubx(class = 0x0a, id = 0x39, fixed_payload_len = 24)]
struct MonSys {
    /// Message version
    msg_ver: u8,
    /// Why the receiver last started, as numbered in the interface description; 0 is unknown
    boot_type: u8,
    /// CPU load in %
    cpu_load: u8,
    /// Maximum CPU load in % since the last start
    cpu_load_max: u8,
    /// Memory usage in %
    mem_usage: u8,
    /// Maximum memory usage in % since the last start
    mem_usage_max: u8,
    /// I/O usage in %
    io_usage: u8,
    /// Maximum I/O usage in % since the last start
    io_usage_max: u8,
    /// Seconds since the last start
    run_time: u32,
    /// Notices since the last start
    notice_count: u16,
    /// Warnings since the last start
    warn_count: u16,
    /// Errors since the last start
    error_count: u16,
    /// Temperature in degrees Celsius
    temp_value: i8,
    reserved0: [u8; 5],
}

use ublox::{cfg_msg::CfgMsgSinglePortBuilder, nav_pos_llh::NavPosLlh, nav_status::NavStatus};
#[cfg(feature = "std")]
use ublox::{UbxPacketCreator, UbxUnknownPacketRef};

#[test]
fn test_cfg_msg_simple() {
    assert_eq!(
        [0xb5, 0x62, 0x06, 0x01, 0x03, 0x00, 0x01, 0x02, 0x01, 0x0E, 0x47],
        CfgMsgSinglePortBuilder::set_rate_for::<NavPosLlh>(1).into_packet_bytes()
    );

    assert_eq!(
        [0xb5, 0x62, 0x06, 0x01, 0x03, 0x00, 0x01, 0x03, 0x01, 0x0F, 0x49],
        CfgMsgSinglePortBuilder::set_rate_for::<NavStatus>(1).into_packet_bytes()
    );
}

#[test]
#[cfg(feature = "std")]
fn test_unknown_packet_create() {
    let mut out = Vec::new();
    UbxUnknownPacketRef {
        payload: &[0x01, 0x02, 0x01],
        class: 0x06,
        msg_id: 0x01,
    }
    .create_packet(&mut out)
    .unwrap();
    assert_eq!(
        CfgMsgSinglePortBuilder::set_rate_for::<NavPosLlh>(1).into_packet_bytes(),
        out[..]
    );

    let mut out = Vec::new();
    UbxUnknownPacketRef {
        payload: &[],
        class: 0x0a,
        msg_id: 0x04,
    }
    .create_packet(&mut out)
    .unwrap();
    assert_eq!([0xb5, 0x62, 0x0a, 0x04, 0x00, 0x00, 0x0e, 0x34], out[..]);
}

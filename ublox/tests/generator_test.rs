use ublox::{
    cfg_msg::CfgMsgSinglePortBuilder,
    cfg_val::CfgKey,
    nav_pos_llh::NavPosLlh,
    nav_status::NavStatus,
    packets::cfg_val::{CfgLayerDel, CfgValDelBuilder},
};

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
fn test_cfg_valdel_lists_the_layers_and_keys() {
    let mut packet = Vec::new();
    CfgValDelBuilder {
        version: 0,
        layers: CfgLayerDel::BBR | CfgLayerDel::FLASH,
        reserved1: 0,
        cfg_keys: &[CfgKey::Uart1Baudrate],
    }
    .extend_to(&mut packet);
    assert_eq!(
        [
            0xb5, 0x62, 0x06, 0x8c, 0x08, 0x00, 0x00, 0x06, 0x00, 0x00, 0x01, 0x00, 0x52, 0x40,
            0x33, 0xae,
        ],
        packet.as_slice()
    );
}

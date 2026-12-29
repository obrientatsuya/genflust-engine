use super::*;
use crate::rtp::{RtpError, RtpHeader, RtpPacket};

fn sample_block() -> ReportBlock {
    ReportBlock {
        ssrc: 0x0102_0304,
        fraction_lost: 25,
        cumulative_lost: -2,
        highest_seq: 0x0001_0010,
        jitter: 42,
        lsr: 0x1234_5678,
        dlsr: 9,
    }
}

#[test]
fn rtp_roundtrip_padding_and_mux_conflict() {
    let packet = RtpPacket {
        header: RtpHeader {
            marker: true,
            payload_type: 96,
            sequence: 7,
            timestamp: 0xdead_beef,
            ssrc: 0x1122_3344,
            csrcs: vec![0xaa, 0xbb],
        },
        payload: b"hello".to_vec(),
    };
    let bytes = packet.encode().unwrap();
    assert_eq!(RtpPacket::decode(&bytes).unwrap(), packet);
    assert!(!is_rtcp(&bytes));
    assert_eq!(demux(&bytes).unwrap(), MediaDatagram::Rtp(packet.clone()));

    let conflict = RtpPacket {
        header: RtpHeader {
            payload_type: 72,
            ..packet.header.clone()
        },
        payload: b"x".to_vec(),
    };
    assert_eq!(
        conflict.encode().unwrap_err(),
        RtpError::PayloadTypeConflict(72)
    );

    // Padding: P=1, payload "ab", 2 bytes de padding (último = 2).
    let mut padded = Vec::new();
    padded.push((2 << 6) | 0x20);
    padded.push(96);
    padded.extend_from_slice(&1u16.to_be_bytes());
    padded.extend_from_slice(&2u32.to_be_bytes());
    padded.extend_from_slice(&3u32.to_be_bytes());
    padded.extend_from_slice(b"ab\x00\x02");
    let decoded = RtpPacket::decode(&padded).unwrap();
    assert_eq!(decoded.payload, b"ab");
    let mut bad_pad = padded.clone();
    *bad_pad.last_mut().unwrap() = 0;
    assert_eq!(
        RtpPacket::decode(&bad_pad).unwrap_err(),
        RtpError::BadPadding
    );
    let mut bad_version = bytes.clone();
    bad_version[0] = 0x40;
    assert_eq!(
        RtpPacket::decode(&bad_version).unwrap_err(),
        RtpError::UnsupportedVersion
    );
    let mut with_ext = bytes.clone();
    with_ext[0] |= 0x10;
    assert_eq!(
        RtpPacket::decode(&with_ext).unwrap_err(),
        RtpError::UnsupportedExtension
    );
    assert!(RtpPacket::decode(&bytes[..8]).is_err());
}

#[test]
fn rtcp_compound_roundtrip_sr_rr_bye_app() {
    let compound = RtcpCompound {
        packets: vec![
            RtcpPacket::SenderReport {
                sender: SenderInfo {
                    ssrc: 0x1020_3040,
                    ntp_msw: 0xe800_0000,
                    ntp_lsw: 0x8000_0001,
                    rtp_timestamp: 9000,
                    packet_count: 10,
                    octet_count: 1000,
                },
                reports: vec![sample_block()],
            },
            RtcpPacket::ReceiverReport {
                ssrc: 0x5060_7080,
                reports: vec![sample_block(), sample_block()],
            },
            RtcpPacket::Bye {
                ssrcs: vec![0x1020_3040, 0x5060_7080],
                reason: Some("bye".into()),
            },
            RtcpPacket::App {
                subtype: 3,
                ssrc: 0x1020_3040,
                name: *b"TEST",
                data: b"data".to_vec(),
            },
        ],
    };
    let bytes = compound.encode().unwrap();
    assert!(is_rtcp(&bytes));
    assert_eq!(RtcpCompound::decode(&bytes).unwrap(), compound);
    assert_eq!(demux(&bytes).unwrap(), MediaDatagram::Rtcp(compound));

    // Padding no fim de um pacote RR: P=1, 4 bytes de padding, length +1 word.
    let rr = RtcpCompound {
        packets: vec![RtcpPacket::ReceiverReport {
            ssrc: 0x0102_0304,
            reports: vec![],
        }],
    };
    let mut rr_bytes = rr.encode().unwrap();
    assert_eq!(rr_bytes.len(), 8);
    rr_bytes[0] |= 0x20;
    rr_bytes[2..4].copy_from_slice(&2u16.to_be_bytes());
    rr_bytes.extend_from_slice(&[0, 0, 0, 4]);
    assert_eq!(RtcpCompound::decode(&rr_bytes).unwrap(), rr);
}

#[test]
fn rtcp_rejects_malformed_unsupported_and_oversize() {
    assert!(RtcpCompound::decode(&[]).is_err());
    assert_eq!(
        RtcpCompound::decode(&[0x40, 200, 0, 0, 0, 0, 0, 0]).unwrap_err(),
        RtcpError::UnsupportedVersion
    );
    // PT 205 (XR) não faz parte do subset.
    assert_eq!(
        RtcpCompound::decode(&[0x80, 205, 0, 0, 0, 0, 0, 0]).unwrap_err(),
        RtcpError::UnsupportedPacketType(205)
    );
    // length maior que buffer.
    assert!(RtcpCompound::decode(&[0x80, 200, 0, 10, 0, 0, 0, 0]).is_err());
    // compound vazio não codifica.
    assert_eq!(
        RtcpCompound { packets: vec![] }.encode().unwrap_err(),
        RtcpError::Malformed
    );
    // 32 report blocks > 5 bits.
    let many = RtcpCompound {
        packets: vec![RtcpPacket::ReceiverReport {
            ssrc: 1,
            reports: vec![sample_block(); 32],
        }],
    };
    assert_eq!(many.encode().unwrap_err(), RtcpError::Malformed);
    // padding inválido (último byte 0).
    let mut bad_pad = [0x80, 201, 1, 0, 0, 0, 0, 1];
    bad_pad[0] |= 0x20;
    bad_pad[2..4].copy_from_slice(&2u16.to_be_bytes());
    let mut padded = bad_pad.to_vec();
    padded.extend_from_slice(&[0, 0, 0, 0]);
    assert_eq!(
        RtcpCompound::decode(&padded).unwrap_err(),
        RtcpError::BadPadding
    );
    // pacote truncado no meio de compound.
    let compound = RtcpCompound {
        packets: vec![RtcpPacket::ReceiverReport {
            ssrc: 7,
            reports: vec![],
        }],
    }
    .encode()
    .unwrap();
    assert!(RtcpCompound::decode(&compound[..7]).is_err());
    // excesso de bytes / tamanho máximo.
    let big = vec![0x80u8; MAX_RTCP_BYTES + 1];
    assert_eq!(RtcpCompound::decode(&big).unwrap_err(), RtcpError::TooLarge);
}

use crate::wire::{Handshake, NetMessage, WireError};

#[test]
fn roundtrip_and_rejects_malformed_without_panic() {
    let msg = NetMessage::Input {
        tick: 42,
        player: 3,
        data: vec![1, 2, 3, 255],
    };
    let bytes = msg.encode();
    assert_eq!(NetMessage::decode(&bytes).unwrap(), msg);
    for cut in 0..bytes.len() {
        assert!(NetMessage::decode(&bytes[..cut]).is_err());
    }
    assert!(NetMessage::decode(&[99]).is_err());
    let mut hello = NetMessage::Hello(Handshake {
        version: 1,
        room_id: [7; 32],
        player: 0,
        seed: 9,
        players: 2,
        code_hash: 1,
        assets_hash: 2,
        math_backend: 1,
    })
    .encode();
    hello[1..5].copy_from_slice(&99u32.to_le_bytes());
    assert_eq!(NetMessage::decode(&hello), Err(WireError::BadVersion(99)));
}

use eclipse_protocol::{
    MAX_SNAP_TAP_PAIRS, PAYLOAD_LEN, Profile, SnapTap, SnapTapError, SnapTapPair, Usage, usage_by_id,
};

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn usage(id: &str) -> Usage {
    *usage_by_id(id).unwrap_or_else(|| panic!("usage {id}"))
}

fn pair(kind: u8, first: &str, second: &str) -> SnapTapPair {
    SnapTapPair {
        kind,
        first: usage(first),
        second: usage(second),
    }
}

fn wasd() -> SnapTap {
    SnapTap::new(true, vec![pair(1, "KeyA", "KeyD"), pair(2, "KeyW", "KeyS")])
        .unwrap_or_else(|e| panic!("{e}"))
}

fn reply_holding(snap_tap: &SnapTap) -> [u8; PAYLOAD_LEN] {
    let mut reply = [0u8; PAYLOAD_LEN];
    reply[0] = 0x89;
    reply[7] = u8::from(snap_tap.enabled());
    for (i, pair) in snap_tap.pairs().iter().enumerate() {
        reply[8 + 3 * i..11 + 3 * i].copy_from_slice(&[pair.kind, pair.first.code, pair.second.code]);
    }
    reply
}

#[test]
fn a_read_names_the_profile() {
    let payload = SnapTap::read_payload(profile(2));
    assert_eq!(&payload[..2], &[0x89, 2]);
    assert!(payload[2..].iter().all(|b| *b == 0));
}

#[test]
fn a_write_carries_the_switch_and_one_triplet_per_pair_from_byte_seven() {
    let payload = wasd().write_payload(profile(3));

    assert_eq!(&payload[..7], &[0x09, 3, 1, 0, 0, 0, 0]);
    assert_eq!(&payload[7..13], &[1, 0x04, 0x07, 2, 0x1a, 0x16]);
    assert!(payload[13..].iter().all(|b| *b == 0));
}

#[test]
fn switched_off_snap_tap_keeps_its_pairs() {
    let off = SnapTap::new(false, wasd().pairs().to_vec()).unwrap_or_else(|e| panic!("{e}"));
    let payload = off.write_payload(profile(1));
    assert_eq!(payload[2], 0);
    assert_eq!(&payload[7..13], &[1, 0x04, 0x07, 2, 0x1a, 0x16]);
}

#[test]
fn a_reply_holds_the_switch_then_the_pairs_until_an_empty_key() {
    let mut reply = reply_holding(&wasd());
    reply[8 + 3 * 3..8 + 3 * 4].copy_from_slice(&[1, 0x04, 0x07]);

    assert_eq!(SnapTap::from_reply(&reply), Ok(wasd()));
}

#[test]
fn forty_pairs_read_back_as_written() {
    let pairs = vec![pair(0, "ArrowLeft", "ArrowRight"); MAX_SNAP_TAP_PAIRS];
    let full = SnapTap::new(false, pairs).unwrap_or_else(|e| panic!("{e}"));

    let payload = full.write_payload(profile(1));
    assert_eq!(&payload[7 + 3 * 39..7 + 3 * 40], &[0, 0x50, 0x4f]);
    assert!(payload[7 + 3 * 40..].iter().all(|b| *b == 0));
    assert_eq!(SnapTap::from_reply(&reply_holding(&full)), Ok(full));
}

#[test]
fn more_than_forty_pairs_are_refused() {
    let pairs = vec![pair(0, "KeyA", "KeyD"); MAX_SNAP_TAP_PAIRS + 1];
    assert_eq!(
        SnapTap::new(true, pairs),
        Err(SnapTapError::TooManyPairs(MAX_SNAP_TAP_PAIRS + 1))
    );
}

#[test]
fn a_reply_naming_an_unknown_key_is_refused() {
    let mut reply = reply_holding(&wasd());
    reply[8 + 2] = 0xb0;
    assert_eq!(SnapTap::from_reply(&reply), Err(SnapTapError::UnknownUsage(0xb0)));
}

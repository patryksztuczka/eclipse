use eclipse_protocol::{ColourSlot, PAYLOAD_LEN, PerKeyChunk, PerKeyColours, Profile, Rgb, SLOTS, key_by_id};

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn colour_slot(n: u8) -> ColourSlot {
    ColourSlot::new(n).unwrap_or_else(|| panic!("colour slot {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

fn byte(n: usize) -> u8 {
    u8::try_from(n).unwrap_or_else(|_| panic!("{n} is not a byte"))
}

fn a_colour_per_key() -> PerKeyColours {
    PerKeyColours::new(std::array::from_fn(|i| {
        Rgb::new(byte(i), byte(100 + i), byte(255 - i))
    }))
}

fn reply_to(read: [u8; PAYLOAD_LEN], written: [u8; PAYLOAD_LEN]) -> [u8; PAYLOAD_LEN] {
    let mut reply = written;
    reply[..4].copy_from_slice(&read[..4]);
    reply
}

#[test]
fn colour_slots_are_numbered_one_to_five() {
    assert_eq!(ColourSlot::new(0), None);
    assert_eq!(ColourSlot::new(6), None);
    assert_eq!(ColourSlot::ALL.map(ColourSlot::number), [1, 2, 3, 4, 5]);
}

#[test]
fn a_read_names_the_profile_the_colour_slot_and_the_chunk() {
    let payload = PerKeyColours::read_payload(profile(2), colour_slot(4), PerKeyChunk::Second);
    assert_eq!(&payload[..4], &[0x8a, 2, 4, 2]);
    assert!(payload[4..].iter().all(|b| *b == 0));
}

#[test]
fn the_first_chunk_carries_red_then_green_and_the_second_blue() {
    let [first, second] = a_colour_per_key().write_payloads(profile(3), colour_slot(5));

    assert_eq!(&first[..7], &[0x0a, 3, 5, 1, 0, 0, 0]);
    let red: Vec<u8> = (0..SLOTS).map(byte).collect();
    let green: Vec<u8> = (0..SLOTS).map(|i| byte(100 + i)).collect();
    assert_eq!(&first[7..7 + SLOTS], red.as_slice());
    assert_eq!(&first[7 + SLOTS..7 + 2 * SLOTS], green.as_slice());
    assert!(first[7 + 2 * SLOTS..].iter().all(|b| *b == 0));

    assert_eq!(&second[..7], &[0x0a, 3, 5, 2, 0, 0, 0]);
    let blue: Vec<u8> = (0..SLOTS).map(|i| byte(255 - i)).collect();
    assert_eq!(&second[7..7 + SLOTS], blue.as_slice());
    assert!(second[7 + SLOTS..].iter().all(|b| *b == 0));
}

#[test]
fn a_key_is_lit_at_its_keymap_slot() {
    let mut colours = PerKeyColours::default();
    assert!(colours.set(slot("KeyA"), Rgb::new(0x12, 0x34, 0x56)));

    let [first, second] = colours.write_payloads(profile(1), colour_slot(1));
    assert_eq!(first[7 + slot("KeyA")], 0x12);
    assert_eq!(first[7 + SLOTS + slot("KeyA")], 0x34);
    assert_eq!(second[7 + slot("KeyA")], 0x56);
    assert_eq!(first[7..].iter().filter(|b| **b != 0).count(), 2);
    assert_eq!(second[7..].iter().filter(|b| **b != 0).count(), 1);
}

#[test]
fn colours_read_back_are_the_colours_written() {
    let colours = a_colour_per_key();
    let [first, second] = colours.write_payloads(profile(2), colour_slot(3));
    let replies =
        PerKeyChunk::ALL.map(|chunk| PerKeyColours::read_payload(profile(2), colour_slot(3), chunk));

    let read = PerKeyColours::from_replies(&reply_to(replies[0], first), &reply_to(replies[1], second));

    assert_eq!(read, colours);
}

#[test]
fn a_slot_past_the_last_key_has_no_colour() {
    let mut colours = a_colour_per_key();
    assert_eq!(colours.colour(SLOTS), None);
    assert!(!colours.set(SLOTS, Rgb::new(1, 2, 3)));
    assert_eq!(colours, a_colour_per_key());
}

#[test]
fn a_reply_holds_one_colour_per_slot_from_byte_seven() {
    let mut first = [0u8; PAYLOAD_LEN];
    let mut second = [0xeeu8; PAYLOAD_LEN];
    first[..4].copy_from_slice(&[0x8a, 1, 2, 1]);
    second[..4].copy_from_slice(&[0x8a, 1, 2, 2]);
    second[7..7 + SLOTS].fill(0);
    first[7 + slot("Space")] = 0xff;
    first[7 + SLOTS + slot("Space")] = 0x80;
    second[7 + slot("Space")] = 0x01;

    let colours = PerKeyColours::from_replies(&first, &second);

    assert_eq!(colours.colour(slot("Space")), Some(Rgb::new(0xff, 0x80, 0x01)));
    assert_eq!(colours.colour(slot("KeyA")), Some(Rgb::new(0, 0, 0)));
}

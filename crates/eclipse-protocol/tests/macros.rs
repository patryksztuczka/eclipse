use eclipse_protocol::{
    Layer, MAX_DELAY_MS, MAX_MACRO_EVENTS, Macro, MacroError, MacroEvent, MacroId, MacroKey, MouseButton,
    PAYLOAD_LEN, Profile, RepeatCount, RepeatMode, RepeatModes, SLOTS, key_by_id, usage_by_id,
};

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn macro_id(n: u8) -> MacroId {
    MacroId::new(n).unwrap_or_else(|| panic!("macro {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

fn key(id: &str) -> MacroKey {
    MacroKey::Key(*usage_by_id(id).unwrap_or_else(|| panic!("usage {id}")))
}

fn event(key: MacroKey, pressed: bool, delay_ms: u16) -> MacroEvent {
    MacroEvent {
        key,
        pressed,
        delay_ms,
    }
}

fn times(n: u8) -> RepeatMode {
    RepeatMode::Times(RepeatCount::new(n).unwrap_or_else(|| panic!("repeat {n}")))
}

fn copy_then_click() -> Macro {
    Macro::new(vec![
        event(key("ControlLeft"), true, 0),
        event(key("KeyC"), true, 30),
        event(key("KeyC"), false, 300),
        event(key("ControlLeft"), false, 0x1234),
        event(MacroKey::Mouse(MouseButton(1)), true, 50),
        event(MacroKey::Mouse(MouseButton(1)), false, MAX_DELAY_MS),
    ])
    .unwrap_or_else(|e| panic!("{e}"))
}

fn reply_to(read: [u8; PAYLOAD_LEN], written: [u8; PAYLOAD_LEN]) -> [u8; PAYLOAD_LEN] {
    let mut reply = written;
    reply[..3].copy_from_slice(&read[..3]);
    reply
}

#[test]
fn macros_are_numbered_one_to_ten() {
    assert_eq!(MacroId::new(0), None);
    assert_eq!(MacroId::new(11), None);
    assert_eq!(MacroId::new(10).map(MacroId::number), Some(10));
}

#[test]
fn a_macro_read_names_the_macro() {
    let payload = Macro::read_payload(macro_id(7));
    assert_eq!(&payload[..2], &[0x85, 7]);
    assert!(payload[2..].iter().all(|b| *b == 0));
}

#[test]
fn each_event_is_its_delay_with_the_key_down_bit_then_its_code() {
    let payload = copy_then_click().write_payload(macro_id(3));

    assert_eq!(&payload[..7], &[0x05, 3, 0, 0, 0, 0, 0]);
    assert_eq!(
        &payload[7..7 + 18],
        &[
            0x80, 0x00, 0xe0, //
            0x80, 0x1e, 0x06, //
            0x01, 0x2c, 0x06, //
            0x12, 0x34, 0xe0, //
            0x80, 0x32, 183, //
            0x7f, 0xff, 183,
        ]
    );
    assert!(payload[7 + 18..].iter().all(|b| *b == 0));
}

#[test]
fn every_mouse_button_a_macro_can_press_has_its_own_code() {
    let buttons = [
        (1, 183),
        (2, 184),
        (3, 185),
        (5, 186),
        (4, 187),
        (6, 192),
        (7, 193),
    ];
    for (button, code) in buttons {
        let one_click = Macro::new(vec![event(MacroKey::Mouse(MouseButton(button)), true, 0)])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(one_click.write_payload(macro_id(1))[9], code, "button {button}");
    }
}

#[test]
fn a_macro_read_back_is_the_macro_written() {
    let written = copy_then_click();
    let reply = reply_to(
        Macro::read_payload(macro_id(4)),
        written.write_payload(macro_id(4)),
    );
    assert_eq!(Macro::from_reply(&reply), Ok(written));
}

#[test]
fn a_full_macro_fills_eighty_events() {
    let events = (0..MAX_MACRO_EVENTS)
        .map(|i| event(key("KeyA"), i % 2 == 0, u16::try_from(i).unwrap_or(0)))
        .collect();
    let full = Macro::new(events).unwrap_or_else(|e| panic!("{e}"));
    let payload = full.write_payload(macro_id(10));

    assert_eq!(payload[7 + 3 * 79 + 2], 0x04);
    assert!(payload[7 + 3 * 80..].iter().all(|b| *b == 0));
    let reply = reply_to(Macro::read_payload(macro_id(10)), payload);
    assert_eq!(Macro::from_reply(&reply), Ok(full));
}

#[test]
fn a_reply_ends_at_the_first_event_without_a_code() {
    let mut reply = [0u8; PAYLOAD_LEN];
    reply[..2].copy_from_slice(&[0x85, 2]);
    reply[7..13].copy_from_slice(&[0x80, 0x05, 0x04, 0x00, 0x10, 0x04]);
    reply[16..19].copy_from_slice(&[0x80, 0x05, 0x05]);

    let read = Macro::from_reply(&reply).unwrap_or_else(|e| panic!("{e}"));

    assert_eq!(
        read.events(),
        &[event(key("KeyA"), true, 5), event(key("KeyA"), false, 16)]
    );
}

#[test]
fn a_macro_past_its_limits_is_refused() {
    let too_long = vec![event(key("KeyA"), true, 0); MAX_MACRO_EVENTS + 1];
    assert_eq!(
        Macro::new(too_long),
        Err(MacroError::TooManyEvents(MAX_MACRO_EVENTS + 1))
    );
    assert_eq!(
        Macro::new(vec![event(key("KeyA"), true, MAX_DELAY_MS + 1)]),
        Err(MacroError::DelayTooLong(MAX_DELAY_MS + 1))
    );
    let dpi = MacroKey::Mouse(MouseButton(8));
    assert_eq!(
        Macro::new(vec![event(dpi, true, 0)]),
        Err(MacroError::MouseButtonNotInMacros(MouseButton(8)))
    );
}

#[test]
fn a_reply_with_a_code_no_key_has_is_refused() {
    let mut reply = [0u8; PAYLOAD_LEN];
    reply[..2].copy_from_slice(&[0x85, 1]);
    reply[7..10].copy_from_slice(&[0x80, 0x00, 0xb0]);
    assert_eq!(Macro::from_reply(&reply), Err(MacroError::UnknownCode(0xb0)));
}

#[test]
fn repeat_counts_start_at_two() {
    assert_eq!(RepeatCount::new(0), None);
    assert_eq!(RepeatCount::new(1), None);
    assert_eq!(RepeatCount::new(255).map(RepeatCount::times), Some(255));
}

#[test]
fn a_repeat_mode_read_names_the_layer_from_zero_and_the_profile() {
    let base = RepeatModes::read_payload(profile(2), Layer::Base);
    let fn_layer = RepeatModes::read_payload(profile(3), Layer::Fn);
    assert_eq!(&base[..3], &[0x84, 0, 2]);
    assert_eq!(&fn_layer[..3], &[0x84, 1, 3]);
    assert!(base[3..].iter().all(|b| *b == 0));
}

#[test]
fn each_slot_holds_two_bytes_of_repeat_mode() {
    let mut modes = RepeatModes::new([RepeatMode::Toggle; SLOTS]);
    assert!(modes.set(slot("Escape"), RepeatMode::Once));
    assert!(modes.set(slot("F1"), times(12)));
    assert!(modes.set(slot("KeyA"), RepeatMode::WhileHeld));

    let payload = modes.write_payload(profile(1), Layer::Fn);

    assert_eq!(&payload[..7], &[0x04, 1, 1, 0, 0, 0, 0]);
    let at = |s: usize| [payload[7 + 2 * s], payload[8 + 2 * s]];
    assert_eq!(at(slot("Escape")), [0x00, 0x01]);
    assert_eq!(at(slot("F1")), [0x00, 12]);
    assert_eq!(at(slot("KeyA")), [0xff, 0xff]);
    assert_eq!(at(slot("KeyB")), [0x00, 0x00]);
    assert!(payload[7 + 2 * SLOTS..].iter().all(|b| *b == 0));
}

#[test]
fn the_fn_layer_starts_at_its_first_slot() {
    let mut modes = RepeatModes::new([RepeatMode::Toggle; SLOTS]);
    assert!(modes.set(0, RepeatMode::WhileHeld));
    assert!(modes.set(SLOTS - 1, RepeatMode::Once));

    let payload = modes.write_payload(profile(2), Layer::Fn);

    assert_eq!(&payload[7..9], &[0xff, 0xff]);
    assert_eq!(&payload[7 + 2 * (SLOTS - 1)..7 + 2 * SLOTS], &[0x00, 0x01]);
}

#[test]
fn repeat_modes_read_back_are_the_modes_written() {
    let mut modes = RepeatModes::new([RepeatMode::Once; SLOTS]);
    for (s, mode) in [
        (3, times(2)),
        (40, RepeatMode::Toggle),
        (95, RepeatMode::WhileHeld),
    ] {
        assert!(modes.set(s, mode));
    }
    for layer in Layer::ALL {
        let reply = reply_to(
            RepeatModes::read_payload(profile(3), layer),
            modes.write_payload(profile(3), layer),
        );
        assert_eq!(RepeatModes::from_reply(&reply), Ok(modes.clone()));
    }
}

#[test]
fn an_unknown_repeat_mode_is_refused_with_its_slot() {
    let mut reply = RepeatModes::new([RepeatMode::Once; SLOTS]).write_payload(profile(1), Layer::Base);
    reply[0] = 0x84;
    reply[7 + 2 * 5..7 + 2 * 6].copy_from_slice(&[0x01, 0x05]);
    assert_eq!(
        RepeatModes::from_reply(&reply),
        Err(MacroError::UnknownRepeatMode {
            slot: 5,
            bytes: [0x01, 0x05]
        })
    );
}

#[test]
fn a_slot_past_the_last_key_has_no_repeat_mode() {
    let mut modes = RepeatModes::new([RepeatMode::Once; SLOTS]);
    assert_eq!(modes.mode(SLOTS), None);
    assert!(!modes.set(SLOTS, RepeatMode::Toggle));
}

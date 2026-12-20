use eclipse_protocol::{
    ColourSlot, Layer, Macro, MacroEvent, MacroId, MacroKey, PAYLOAD_LEN, PerKeyChunk, PerKeyColours,
    Profile, REPORT_ID, RepeatMode, RepeatModes, Reply, ReplyError, Request, Rgb, SLOTS, SnapTap,
    SnapTapPair, Timing, usage_by_id,
};

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn colour_slot(n: u8) -> ColourSlot {
    ColourSlot::new(n).unwrap_or_else(|| panic!("colour slot {n}"))
}

fn macro_id(n: u8) -> MacroId {
    MacroId::new(n).unwrap_or_else(|| panic!("macro {n}"))
}

fn key(id: &str) -> MacroKey {
    MacroKey::Key(*usage_by_id(id).unwrap_or_else(|| panic!("usage {id}")))
}

fn byte(n: usize) -> u8 {
    u8::try_from(n).unwrap_or_else(|_| panic!("{n} is not a byte"))
}

fn reply(payload: [u8; PAYLOAD_LEN]) -> Reply {
    let mut report = vec![REPORT_ID];
    report.extend_from_slice(&payload);
    Reply::from_report(&report).unwrap_or_else(|e| panic!("{e}"))
}

fn reply_to(read: &Request, written: [u8; PAYLOAD_LEN]) -> Reply {
    let mut payload = written;
    payload[0] = read.command();
    reply(payload)
}

fn rainbow() -> PerKeyColours {
    PerKeyColours::new(std::array::from_fn(|i| {
        Rgb::new(byte(i), byte(100 + i), byte(255 - i))
    }))
}

fn copy() -> Macro {
    Macro::new(vec![
        MacroEvent {
            key: key("ControlLeft"),
            pressed: true,
            delay_ms: 0,
        },
        MacroEvent {
            key: key("KeyC"),
            pressed: true,
            delay_ms: 20,
        },
    ])
    .unwrap_or_else(|e| panic!("{e}"))
}

fn wasd() -> SnapTap {
    let pair = |first: &str, second: &str| SnapTapPair {
        kind: 1,
        first: *usage_by_id(first).unwrap_or_else(|| panic!("usage {first}")),
        second: *usage_by_id(second).unwrap_or_else(|| panic!("usage {second}")),
    };
    SnapTap::new(true, vec![pair("KeyA", "KeyD"), pair("KeyW", "KeyS")]).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn each_new_read_names_what_it_reads() {
    let cases = [
        (
            Request::ReadPerKeyColours(profile(2), colour_slot(4), PerKeyChunk::Second),
            vec![0x8a, 2, 4, 2],
        ),
        (Request::ReadMacro(macro_id(7)), vec![0x85, 7]),
        (Request::ReadRepeatModes(profile(3), Layer::Fn), vec![0x84, 1, 3]),
        (Request::ReadSnapTap(profile(1)), vec![0x89, 1]),
    ];
    for (request, header) in cases {
        let payload = request.encode();
        assert_eq!(&payload[..header.len()], header.as_slice(), "{request:?}");
        assert!(payload[header.len()..].iter().all(|b| *b == 0), "{request:?}");
        assert!(!request.writes(), "{request:?}");
    }
}

#[test]
fn a_per_key_write_is_two_requests_one_per_chunk() {
    let colours = rainbow();
    let [first, second] = colours.write_payloads(profile(3), colour_slot(5));
    let write =
        |chunk| Request::WritePerKeyColours(profile(3), colour_slot(5), chunk, Box::new(colours.clone()));

    assert_eq!(write(PerKeyChunk::First).encode(), first);
    assert_eq!(write(PerKeyChunk::Second).encode(), second);
    assert_eq!(&write(PerKeyChunk::Second).encode()[..4], &[0x0a, 3, 5, 2]);
    assert!(write(PerKeyChunk::First).writes());
}

#[test]
fn each_new_write_carries_its_record() {
    let modes = RepeatModes::new([RepeatMode::WhileHeld; SLOTS]);
    let timing = Timing {
        sleep_minutes: 10,
        debounce_ms: 8,
    };
    let cases = [
        (
            Request::WriteMacro(macro_id(3), copy()),
            copy().write_payload(macro_id(3)),
        ),
        (
            Request::WriteRepeatModes(profile(2), Layer::Base, Box::new(modes.clone())),
            modes.write_payload(profile(2), Layer::Base),
        ),
        (
            Request::WriteSnapTap(profile(1), wasd()),
            wasd().write_payload(profile(1)),
        ),
        (Request::WriteTiming(timing), timing.write_payload()),
    ];
    for (request, payload) in cases {
        assert_eq!(request.encode(), payload, "{request:?}");
        assert!(request.writes(), "{request:?}");
    }
    assert_eq!(&Request::WriteTiming(timing).encode()[..3], &[0x0b, 10, 8]);
}

#[test]
fn per_key_colours_come_from_both_chunks() {
    let colours = rainbow();
    let [first, second] = colours.write_payloads(profile(1), colour_slot(2));
    let read = |chunk| Request::ReadPerKeyColours(profile(1), colour_slot(2), chunk);
    let replies = [(PerKeyChunk::First, first), (PerKeyChunk::Second, second)].map(|(chunk, written)| {
        reply_to(&read(chunk), written)
            .answering(&read(chunk))
            .unwrap_or_else(|e| panic!("{e}"))
    });

    assert_eq!(Reply::per_key_colours(&replies[0], &replies[1]), colours);
}

#[test]
fn a_macro_repeat_modes_and_snap_tap_decode_from_their_replies() {
    let read = Request::ReadMacro(macro_id(4));
    let stored = reply_to(&read, copy().write_payload(macro_id(4)));
    assert_eq!(stored.macro_contents(), Ok(copy()));

    let mut modes = RepeatModes::new([RepeatMode::Once; SLOTS]);
    assert!(modes.set(10, RepeatMode::Toggle));
    let read = Request::ReadRepeatModes(profile(2), Layer::Fn);
    let stored = reply_to(&read, modes.write_payload(profile(2), Layer::Fn));
    assert_eq!(stored.repeat_modes(), Ok(modes));

    let mut payload = [0u8; PAYLOAD_LEN];
    payload[0] = 0x89;
    payload[7] = 1;
    payload[8..14].copy_from_slice(&[1, 0x04, 0x07, 1, 0x1a, 0x16]);
    assert_eq!(reply(payload).snap_tap(), Ok(wasd()));
}

#[test]
fn a_reply_for_another_chunk_or_colour_slot_is_refused() {
    let first = Request::ReadPerKeyColours(profile(1), colour_slot(2), PerKeyChunk::First);
    let second = Request::ReadPerKeyColours(profile(1), colour_slot(2), PerKeyChunk::Second);
    let other_slot = Request::ReadPerKeyColours(profile(1), colour_slot(3), PerKeyChunk::First);
    let answer = reply_to(&first, first.encode());

    assert!(answer.clone().answering(&first).is_ok());
    assert!(matches!(
        answer.clone().answering(&second),
        Err(ReplyError::WrongTarget { .. })
    ));
    assert!(matches!(
        answer.answering(&other_slot),
        Err(ReplyError::WrongTarget { .. })
    ));
}

#[test]
fn a_reply_for_another_macro_or_layer_is_refused() {
    let answer = reply_to(
        &Request::ReadMacro(macro_id(1)),
        Request::ReadMacro(macro_id(1)).encode(),
    );
    assert!(matches!(
        answer.answering(&Request::ReadMacro(macro_id(2))),
        Err(ReplyError::WrongTarget { .. })
    ));

    let base = Request::ReadRepeatModes(profile(1), Layer::Base);
    let answer = reply_to(&base, base.encode());
    assert!(answer.clone().answering(&base).is_ok());
    assert!(matches!(
        answer.answering(&Request::ReadRepeatModes(profile(1), Layer::Fn)),
        Err(ReplyError::WrongTarget { .. })
    ));
}

#[test]
fn a_reply_to_another_new_command_is_refused() {
    let snap_tap = Request::ReadSnapTap(profile(1));
    let answer = reply_to(&Request::ReadMacro(macro_id(1)), [0u8; PAYLOAD_LEN]);
    assert_eq!(
        answer.answering(&snap_tap),
        Err(ReplyError::WrongEcho {
            expected: 0x89,
            got: 0x85
        })
    );
}

fn one_of_each() -> Vec<Request> {
    let colours = Box::new(PerKeyColours::default());
    let modes = Box::new(RepeatModes::new([RepeatMode::Once; SLOTS]));
    let fixture = include_str!("fixtures/onionite-87-ansi-bl.replies");
    let recorded = eclipse_protocol::Recording::parse(fixture).unwrap_or_else(|e| panic!("fixture: {e}"));
    let settings = recorded
        .get("p1")
        .unwrap_or_else(|| panic!("no p1"))
        .profile_settings();
    let keymap = recorded.get("p1k1").unwrap_or_else(|| panic!("no p1k1")).keymap();
    vec![
        Request::ReadActiveProfile,
        Request::ReadVersion,
        Request::ReadTiming,
        Request::ReadSettings(profile(1)),
        Request::ReadKeymap(profile(1), Layer::Base),
        Request::ReadPerKeyColours(profile(1), colour_slot(1), PerKeyChunk::First),
        Request::ReadMacro(macro_id(1)),
        Request::ReadRepeatModes(profile(1), Layer::Base),
        Request::ReadSnapTap(profile(1)),
        Request::SelectProfile(profile(1)),
        Request::WriteSettings(Box::new(settings)),
        Request::WriteKeymap(profile(1), Layer::Base, Box::new(keymap)),
        Request::WritePerKeyColours(profile(1), colour_slot(1), PerKeyChunk::First, colours),
        Request::WriteMacro(macro_id(1), copy()),
        Request::WriteRepeatModes(profile(1), Layer::Base, modes),
        Request::WriteSnapTap(profile(1), wasd()),
        Request::WriteTiming(Timing {
            sleep_minutes: 0,
            debounce_ms: 5,
        }),
    ]
}

#[test]
fn only_the_commands_checked_on_a_keyboard_are_checked() {
    let checked: Vec<u8> = one_of_each()
        .iter()
        .filter(|r| r.checked())
        .map(Request::command)
        .collect();
    assert_eq!(checked, [0x81, 0x88, 0x8b, 0x82, 0x83, 0x01, 0x02, 0x03]);
}

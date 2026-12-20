use onionite_protocol::{
    Action, Direction, Effect, FirmwareCode, Layer, Lighting, Profile, Reply, ReplyError, Request, Rgb,
    factory_keymap, key_by_id,
};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn report(name: &str) -> Vec<u8> {
    let line = FIXTURE
        .lines()
        .find_map(|line| line.strip_prefix(name).and_then(|rest| rest.strip_prefix(' ')))
        .unwrap_or_else(|| panic!("no reply named {name}"));
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap_or_else(|e| panic!("{name}: {e}")))
        .collect()
}

fn reply(name: &str, request: &Request) -> Reply {
    Reply::from_report(&report(name))
        .and_then(|reply| reply.answering(request))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

#[test]
fn the_keyboard_reports_its_identity_and_firmware() {
    let version = reply("ver", &Request::ReadVersion).version();
    assert_eq!(
        (version.vendor_id, version.product_id, version.firmware),
        (0x342d, 0xe40f, 0x2028)
    );
}

#[test]
fn the_active_profile_is_counted_from_zero() {
    assert_eq!(
        reply("cur", &Request::ReadActiveProfile).active_profile(),
        Some(profile(3))
    );
}

#[test]
fn timing_carries_the_debounce() {
    assert_eq!(reply("time", &Request::ReadTiming).timing().debounce_ms, 5);
}

#[test]
fn the_base_layer_maps_each_key_to_itself() {
    let keymap = reply("p1k1", &Request::ReadKeymap(profile(1), Layer::Base)).keymap();
    assert_eq!(keymap.action(slot("KeyA")), Some(Action::Key(0x04)));
    assert_eq!(keymap.action(slot("AltRight")), Some(Action::Key(0xe6)));
    assert_eq!(keymap.action(slot("MetaLeft")), Some(Action::Key(0xe3)));
    assert_eq!(
        keymap.action(slot("Fn")),
        Some(Action::Firmware(FirmwareCode::FN))
    );
}

#[test]
fn fn_w_and_fn_m_switch_the_firmware_mode() {
    let keymap = reply("p2k2", &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert_eq!(
        keymap.action(slot("KeyW")),
        Some(Action::Firmware(FirmwareCode::WINDOWS_MODE))
    );
    assert_eq!(
        keymap.action(slot("KeyM")),
        Some(Action::Firmware(FirmwareCode::MAC_MODE))
    );
}

#[test]
fn writing_back_an_unchanged_keymap_sends_the_bytes_it_read() {
    let request = Request::ReadKeymap(profile(3), Layer::Base);
    let keymap = reply("p3k1", &request).keymap();
    let payload = Request::WriteKeymap(profile(3), Layer::Base, Box::new(keymap.clone())).encode();
    assert_eq!(&payload[..3], &[0x03, 3, 1]);
    assert_eq!(&payload[7..], keymap.as_bytes());
}

#[test]
fn remapping_one_key_changes_only_its_slot() {
    let before = reply("p1k1", &Request::ReadKeymap(profile(1), Layer::Base)).keymap();
    let mut after = before.clone();
    assert!(after.set(slot("AltLeft"), Action::Key(0xe3)));
    assert_eq!(after.changed_slots(&before), vec![slot("AltLeft")]);
    assert_eq!(after.action(slot("AltLeft")), Some(Action::Key(0xe3)));
}

#[test]
fn lighting_reads_effect_levels_and_colors() {
    let record = reply("p3", &Request::ReadLighting(profile(3))).lighting_record();
    assert_eq!(
        record.lighting(),
        Lighting {
            effect: Effect::WAVE,
            brightness: 4,
            speed: 3,
            direction: Some(Direction::Right),
            rainbow: true,
            color: Rgb::new(255, 0, 0),
        }
    );
}

#[test]
fn rewriting_unchanged_lighting_keeps_every_byte() {
    let record = reply("p1", &Request::ReadLighting(profile(1))).lighting_record();
    let rewritten = record.with_lighting(&record.lighting(), 5);
    let mut expected = report("p1")[1..].to_vec();
    expected[0] = 0x02;
    assert_eq!(rewritten.write_payload().to_vec(), expected);
}

#[test]
fn choosing_a_solid_color_turns_rainbow_off_for_that_effect() {
    let record = reply("p3", &Request::ReadLighting(profile(3))).lighting_record();
    let solid = Lighting {
        effect: Effect::SOLID,
        rainbow: false,
        color: Rgb::new(10, 20, 30),
        direction: None,
        ..record.lighting()
    };
    let written = record.with_lighting(&solid, 5);
    assert_eq!(written.lighting(), solid);
}

#[test]
fn a_reply_to_another_command_is_refused() {
    let err = Reply::from_report(&report("p1k1")).and_then(|r| r.answering(&Request::ReadVersion));
    assert_eq!(
        err,
        Err(ReplyError::WrongEcho {
            expected: 0x88,
            got: 0x83
        })
    );
}

#[test]
fn a_reply_for_another_layer_is_refused() {
    let err = Reply::from_report(&report("p1k1"))
        .and_then(|r| r.answering(&Request::ReadKeymap(profile(1), Layer::Fn)));
    assert!(matches!(err, Err(ReplyError::WrongTarget { .. })));
}

#[test]
fn an_untouched_keyboard_matches_the_factory_keymap() {
    let base = reply("p2k1", &Request::ReadKeymap(profile(2), Layer::Base)).keymap();
    let fn_layer = reply("p2k2", &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert_eq!(factory_keymap(Layer::Base, &base), base);
    assert_eq!(factory_keymap(Layer::Fn, &fn_layer), fn_layer);
}

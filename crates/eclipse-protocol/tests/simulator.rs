use eclipse_protocol::{
    Action, Effect, Layer, Lighting, Profile, Recording, Request, Rgb, Simulator, key_by_id,
};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn fixture() -> Recording {
    Recording::parse(FIXTURE).unwrap_or_else(|e| panic!("fixture: {e}"))
}

fn simulator() -> Simulator {
    Simulator::from_recording(&fixture()).unwrap_or_else(|| panic!("the fixture holds every read"))
}

fn profile(n: u8) -> Profile {
    Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
}

fn slot(id: &str) -> usize {
    key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
}

fn ask(simulator: &mut Simulator, request: &Request) -> eclipse_protocol::Reply {
    simulator
        .answer(request)
        .answering(request)
        .unwrap_or_else(|e| panic!("{request:?}: {e}"))
}

#[test]
fn a_fresh_keyboard_answers_every_read_with_the_recorded_bytes() {
    let recording = fixture();
    let mut simulator = simulator();
    for (name, request) in Recording::reads() {
        assert_eq!(Some(&simulator.answer(&request)), recording.get(&name), "{name}");
    }
}

#[test]
fn a_written_keymap_is_read_back() {
    let mut simulator = simulator();
    let read = Request::ReadKeymap(profile(1), Layer::Base);
    let mut keymap = ask(&mut simulator, &read).keymap();
    assert!(keymap.set(slot("AltLeft"), Action::Key(0xe3)));
    ask(
        &mut simulator,
        &Request::WriteKeymap(profile(1), Layer::Base, Box::new(keymap.clone())),
    );
    assert_eq!(ask(&mut simulator, &read).keymap(), keymap);
}

#[test]
fn a_keymap_write_leaves_the_other_layers_alone() {
    let recording = fixture();
    let mut simulator = simulator();
    let mut keymap = ask(&mut simulator, &Request::ReadKeymap(profile(2), Layer::Fn)).keymap();
    assert!(keymap.set(slot("KeyQ"), Action::Key(0x04)));
    ask(
        &mut simulator,
        &Request::WriteKeymap(profile(2), Layer::Fn, Box::new(keymap)),
    );
    for name in ["p2k1", "p1k2", "p3k2"] {
        let (_, request) = Recording::reads()
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is a read"));
        assert_eq!(Some(&simulator.answer(&request)), recording.get(name), "{name}");
    }
}

#[test]
fn selecting_a_profile_makes_it_active() {
    let mut simulator = simulator();
    assert_eq!(
        ask(&mut simulator, &Request::ReadActiveProfile).active_profile(),
        Some(profile(3))
    );
    ask(&mut simulator, &Request::SelectProfile(profile(1)));
    assert_eq!(
        ask(&mut simulator, &Request::ReadActiveProfile).active_profile(),
        Some(profile(1))
    );
}

#[test]
fn written_lighting_is_read_back_as_the_payload_behind_the_echo() {
    let mut simulator = simulator();
    let read = Request::ReadSettings(profile(2));
    let settings = ask(&mut simulator, &read).profile_settings();
    let solid = Lighting {
        effect: Effect::SOLID,
        rainbow: false,
        color: Rgb::new(10, 20, 30),
        direction: None,
        ..settings.lighting()
    };
    let written = settings.with_lighting(&solid, 5);
    ask(&mut simulator, &Request::WriteSettings(Box::new(written.clone())));
    let stored = ask(&mut simulator, &read);
    let mut expected = written.write_payload();
    expected[0] = 0x82;
    assert_eq!(stored.as_bytes(), &expected);
    assert_eq!(stored.profile_settings().lighting(), solid);
}

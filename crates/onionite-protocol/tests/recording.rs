use onionite_protocol::{Layer, Profile, Recording, RecordingError, ReplyError, Request};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn fixture() -> Recording {
    Recording::parse(FIXTURE).unwrap_or_else(|e| panic!("fixture: {e}"))
}

#[test]
fn a_recording_written_back_as_text_matches_the_file_it_came_from() {
    assert_eq!(fixture().to_text(), FIXTURE);
}

#[test]
fn the_fixture_answers_every_read_a_backup_holds() {
    let recording = fixture();
    for (name, request) in Recording::reads() {
        assert!(recording.reply(&request).is_some(), "no reply for {name}");
    }
}

#[test]
fn a_read_finds_the_reply_recorded_under_its_name() {
    let recording = fixture();
    let profile = Profile::new(2).unwrap_or_else(|| panic!("profile 2"));
    let fn_layer = recording.reply(&Request::ReadKeymap(profile, Layer::Fn));
    assert_eq!(fn_layer.as_ref(), recording.get("p2k2"));
    assert_ne!(fn_layer.as_ref(), recording.get("p2k1"));
}

#[test]
fn a_line_without_a_name_is_refused_with_its_number() {
    let text = format!("{}\n07810200", FIXTURE.lines().next().unwrap_or_default());
    assert_eq!(Recording::parse(&text), Err(RecordingError::NoName { line: 2 }));
}

#[test]
fn a_line_that_is_not_hex_is_refused() {
    assert_eq!(
        Recording::parse("cur 07zz"),
        Err(RecordingError::BadHex { line: 1 })
    );
}

#[test]
fn a_reply_on_another_report_is_refused() {
    let line = FIXTURE
        .lines()
        .next()
        .unwrap_or_default()
        .replacen(" 07", " 08", 1);
    assert_eq!(
        Recording::parse(&line),
        Err(RecordingError::Reply {
            line: 1,
            error: ReplyError::WrongReportId(0x08)
        })
    );
}

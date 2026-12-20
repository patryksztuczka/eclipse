use eclipse_protocol::{
    ColourSlot, Layer, MacroId, PerKeyChunk, Profile, Recording, RecordingError, Reply, ReplyError, Request,
};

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

fn answer_to(request: &Request) -> Reply {
    let mut report = vec![eclipse_protocol::REPORT_ID];
    report.extend_from_slice(&request.encode());
    report[1] = request.command();
    report[60] = 0x5a;
    Reply::from_report(&report).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_recording_answers_the_new_reads_under_the_record_scripts_names() {
    let profile = |n| Profile::new(n).unwrap_or_else(|| panic!("profile {n}"));
    let colour_slot = |n| ColourSlot::new(n).unwrap_or_else(|| panic!("colour slot {n}"));
    let reads = [
        (
            "p1c2x1",
            Request::ReadPerKeyColours(profile(1), colour_slot(2), PerKeyChunk::First),
        ),
        (
            "p1c2x2",
            Request::ReadPerKeyColours(profile(1), colour_slot(2), PerKeyChunk::Second),
        ),
        ("p3r0", Request::ReadRepeatModes(profile(3), Layer::Base)),
        ("p3r1", Request::ReadRepeatModes(profile(3), Layer::Fn)),
        (
            "m10",
            Request::ReadMacro(MacroId::new(10).unwrap_or_else(|| panic!("macro 10"))),
        ),
        ("p2snap", Request::ReadSnapTap(profile(2))),
    ];
    let mut text = FIXTURE.to_owned();
    for (name, request) in &reads {
        let mut one = Recording::default();
        one.push(*name, answer_to(request));
        text.push_str(&one.to_text());
    }
    let recording = Recording::parse(&text).unwrap_or_else(|e| panic!("{e}"));

    for (name, request) in &reads {
        assert_eq!(recording.reply(request), Some(answer_to(request)), "{name}");
    }
    assert_eq!(
        recording.reply(&Request::ReadPerKeyColours(
            profile(1),
            colour_slot(3),
            PerKeyChunk::First
        )),
        None
    );
}

#[test]
fn a_backup_holds_only_the_checked_reads() {
    let mut names: Vec<String> = Recording::reads().into_iter().map(|(name, _)| name).collect();
    let mut recorded: Vec<&str> = FIXTURE
        .lines()
        .filter_map(|line| line.split_once(' ').map(|(name, _)| name))
        .collect();
    names.sort();
    recorded.sort();
    assert_eq!(names, recorded);
    assert!(Recording::reads().iter().all(|(_, request)| request.checked()));
}

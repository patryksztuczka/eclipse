use eclipse_protocol::{Recording, Reply, Request, Timing};

const FIXTURE: &str = include_str!("fixtures/onionite-87-ansi-bl.replies");

fn recorded_timing() -> Reply {
    Recording::parse(FIXTURE)
        .unwrap_or_else(|e| panic!("fixture: {e}"))
        .get("time")
        .cloned()
        .unwrap_or_else(|| panic!("no reply named time"))
        .answering(&Request::ReadTiming)
        .unwrap_or_else(|e| panic!("time: {e}"))
}

#[test]
fn a_timing_write_carries_sleep_then_debounce() {
    let timing = Timing {
        sleep_minutes: 10,
        debounce_ms: 8,
    };
    let payload = timing.write_payload();
    assert_eq!(&payload[..3], &[0x0b, 10, 8]);
    assert!(payload[3..].iter().all(|b| *b == 0));
}

#[test]
fn writing_back_the_recorded_timing_sends_the_bytes_it_read() {
    let reply = recorded_timing();
    let payload = reply.timing().write_payload();
    assert_eq!(&payload[1..3], &reply.as_bytes()[1..3]);
    assert_eq!(payload[2], 5);
}

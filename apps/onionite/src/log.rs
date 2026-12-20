use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

const LIMIT: u64 = 1024 * 1024;

static FILE: OnceLock<PathBuf> = OnceLock::new();

pub fn keep_in(file: Option<PathBuf>) {
    if let Some(file) = file {
        FILE.set(file).ok();
    }
}

pub fn line(message: &str) {
    if let Some(file) = FILE.get() {
        append(file, message, SystemTime::now()).ok();
    }
}

fn append(file: &Path, message: &str, now: SystemTime) -> io::Result<()> {
    if fs::metadata(file).is_ok_and(|m| m.len() > LIMIT) {
        fs::rename(file, file.with_extension("old.log"))?;
    }
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut out = OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(out, "{} {message}", timestamp(now))
}

fn timestamp(now: SystemTime) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (year, month, day) = civil(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn civil(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secs)
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("onionite-log-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        dir
    }

    #[test]
    fn a_timestamp_is_utc_to_the_second() {
        assert_eq!(timestamp(at(0)), "1970-01-01T00:00:00Z");
        assert_eq!(timestamp(at(951_868_799)), "2000-02-29T23:59:59Z");
        assert_eq!(timestamp(at(1_797_786_843)), "2026-12-20T17:14:03Z");
    }

    #[test]
    fn lines_are_appended_under_a_timestamp() {
        let dir = scratch("append");
        let file = dir.join("onionite.log");
        append(&file, "Lost the keyboard: HID", at(0)).ok();
        append(&file, "Could not save auto switch", at(1)).ok();
        let text = fs::read_to_string(&file).unwrap_or_default();
        fs::remove_dir_all(&dir).ok();
        assert_eq!(
            text,
            "1970-01-01T00:00:00Z Lost the keyboard: HID\n1970-01-01T00:00:01Z Could not save auto switch\n"
        );
    }

    #[test]
    fn a_log_over_the_limit_starts_again_and_keeps_one_old_file() {
        let dir = scratch("rotate");
        let file = dir.join("onionite.log");
        fs::create_dir_all(&dir).ok();
        let full = vec![b'x'; usize::try_from(LIMIT).unwrap_or(usize::MAX) + 1];
        fs::write(&file, &full).ok();
        append(&file, "after", at(0)).ok();
        let current = fs::read_to_string(&file).unwrap_or_default();
        let old = fs::metadata(dir.join("onionite.old.log")).map_or(0, |m| m.len());
        fs::remove_dir_all(&dir).ok();
        assert_eq!(current, "1970-01-01T00:00:00Z after\n");
        assert_eq!(old, LIMIT + 1);
    }
}

use std::fmt;

use crate::REPORT_ID;
use crate::reply::{Reply, ReplyError};
use crate::request::{Layer, Profile, Request};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordingError {
    NoName { line: usize },
    BadHex { line: usize },
    Reply { line: usize, error: ReplyError },
}

impl fmt::Display for RecordingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordingError::NoName { line } => write!(f, "line {line} has no reply name"),
            RecordingError::BadHex { line } => write!(f, "line {line} is not hex"),
            RecordingError::Reply { line, error } => write!(f, "line {line}: {error}"),
        }
    }
}

impl std::error::Error for RecordingError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recording {
    replies: Vec<(String, Reply)>,
}

impl Recording {
    pub fn reads() -> Vec<(String, Request)> {
        let mut reads = vec![
            ("ver".to_owned(), Request::ReadVersion),
            ("time".to_owned(), Request::ReadTiming),
            ("cur".to_owned(), Request::ReadActiveProfile),
        ];
        for profile in Profile::ALL {
            let n = profile.number();
            reads.push((format!("p{n}"), Request::ReadLighting(profile)));
            reads.push((format!("p{n}k1"), Request::ReadKeymap(profile, Layer::Base)));
            reads.push((format!("p{n}k2"), Request::ReadKeymap(profile, Layer::Fn)));
        }
        reads
    }

    pub fn parse(text: &str) -> Result<Recording, RecordingError> {
        let mut recording = Recording::default();
        for (i, row) in text.lines().enumerate().filter(|(_, row)| !row.trim().is_empty()) {
            let line = i + 1;
            let (name, hex) = row.split_once(' ').ok_or(RecordingError::NoName { line })?;
            let report = decode_hex(hex.trim()).ok_or(RecordingError::BadHex { line })?;
            let reply = Reply::from_report(&report).map_err(|error| RecordingError::Reply { line, error })?;
            recording.push(name, reply);
        }
        Ok(recording)
    }

    pub fn get(&self, name: &str) -> Option<&Reply> {
        self.replies
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, reply)| reply)
    }

    pub fn reply(&self, request: &Request) -> Option<Reply> {
        let (name, _) = Self::reads().into_iter().find(|(_, read)| read == request)?;
        self.get(&name)?.clone().answering(request).ok()
    }

    pub fn push(&mut self, name: impl Into<String>, reply: Reply) {
        self.replies.push((name.into(), reply));
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (name, reply) in &self.replies {
            text.push_str(name);
            text.push(' ');
            text.push_str(&format!("{REPORT_ID:02x}"));
            text.extend(reply.as_bytes().iter().map(|byte| format!("{byte:02x}")));
            text.push('\n');
        }
        text
    }
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}

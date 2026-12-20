use std::ffi::CString;
use std::fmt;
use std::thread;
use std::time::Duration;

use hidapi::{HidApi, HidDevice, HidError};
use onionite_protocol::{
    CONFIG_USAGE_PAGE, PAYLOAD_LEN, PRODUCT_ID, REPORT_ID, Reply, ReplyError, Request, VENDOR_ID,
};

const REPORT_LEN: usize = PAYLOAD_LEN + 1;
const FIRST_WAIT: Duration = Duration::from_millis(20);
const RETRY_WAIT: Duration = Duration::from_millis(40);
const ATTEMPTS: usize = 6;

#[derive(Debug)]
pub enum Error {
    Hid(HidError),
    Reply(ReplyError),
    NotConnected,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Hid(e) => write!(f, "HID: {e}"),
            Error::Reply(e) => write!(f, "{e}"),
            Error::NotConnected => write!(f, "the keyboard is not connected"),
        }
    }
}

impl std::error::Error for Error {}

impl From<HidError> for Error {
    fn from(e: HidError) -> Self {
        Error::Hid(e)
    }
}

pub trait Transport {
    fn send(&self, request: &Request) -> Result<Reply, Error>;
}

pub trait Port {
    type Transport: Transport;

    fn open(&mut self) -> Result<Option<Self::Transport>, Error>;
}

pub struct Bus {
    api: HidApi,
}

impl fmt::Debug for Bus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bus").finish_non_exhaustive()
    }
}

impl Bus {
    pub fn new() -> Result<Bus, Error> {
        Ok(Bus { api: HidApi::new()? })
    }
}

impl Port for Bus {
    type Transport = Keyboard;

    fn open(&mut self) -> Result<Option<Keyboard>, Error> {
        self.api.reset_devices()?;
        self.api.add_devices(VENDOR_ID, PRODUCT_ID)?;
        let Some(path) = self
            .api
            .device_list()
            .find(|d| d.usage_page() == CONFIG_USAGE_PAGE)
            .map(|d| d.path().to_owned())
        else {
            return Ok(None);
        };
        let device = self.api.open_path(&path)?;
        Ok(Some(Keyboard { device, path }))
    }
}

pub struct Keyboard {
    device: HidDevice,
    path: CString,
}

impl fmt::Debug for Keyboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Keyboard")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl Transport for Keyboard {
    fn send(&self, request: &Request) -> Result<Reply, Error> {
        let mut report = [0u8; REPORT_LEN];
        report[0] = REPORT_ID;
        report[1..].copy_from_slice(&request.encode());
        self.device.send_feature_report(&report)?;
        thread::sleep(FIRST_WAIT);
        let mut last = None;
        for _ in 0..ATTEMPTS {
            let mut answer = [0u8; REPORT_LEN];
            answer[0] = REPORT_ID;
            let len = self.device.get_feature_report(&mut answer)?;
            match Reply::from_report(&answer[..len.min(REPORT_LEN)]).and_then(|r| r.answering(request)) {
                Ok(reply) => return Ok(reply),
                Err(e) => last = Some(e),
            }
            thread::sleep(RETRY_WAIT);
        }
        Err(last.map_or(Error::NotConnected, Error::Reply))
    }
}

#[cfg(feature = "sim")]
pub mod sim;

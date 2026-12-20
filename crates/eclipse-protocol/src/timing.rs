use crate::reply::Timing;
use crate::request::PAYLOAD_LEN;

const WRITE: u8 = 0x0b;

impl Timing {
    pub fn write_payload(&self) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = WRITE;
        payload[1] = self.sleep_minutes;
        payload[2] = self.debounce_ms;
        payload
    }
}

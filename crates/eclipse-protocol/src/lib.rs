mod action;
mod factory;
mod keymap;
mod layout;
mod lighting;
mod macros;
mod model;
mod per_key;
mod profile_settings;
mod recording;
mod reply;
mod request;
mod simulator;
mod snap_tap;
mod timing;
mod usage;

pub use action::{Action, ConsumerCode, FirmwareCode, Mods, MouseButton, ProfileCycle};
pub use factory::factory_keymap;
pub use keymap::{KEYMAP_BYTES, Keymap, SLOTS};
pub use layout::{KEYS, Layout, PhysicalKey, key_by_id, key_in_slot};
pub use lighting::{Direction, Effect, Lighting, MAX_LEVEL, Rgb};
pub use macros::{
    MAX_DELAY_MS, MAX_MACRO_EVENTS, MAX_MACROS, Macro, MacroError, MacroEvent, MacroId, MacroKey,
    RepeatCount, RepeatMode, RepeatModes,
};
pub use model::{MODELS, Model, PRODUCT_IDS};
pub use per_key::{ColourSlot, PerKeyChunk, PerKeyColours};
pub use profile_settings::ProfileSettings;
pub use recording::{Recording, RecordingError};
pub use reply::{DeviceVersion, Reply, ReplyError, Timing};
pub use request::{Layer, PAYLOAD_LEN, Profile, Request};
pub use simulator::Simulator;
pub use snap_tap::{MAX_SNAP_TAP_PAIRS, SnapTap, SnapTapError, SnapTapPair};
pub use usage::{USAGES, Usage, usage_by_code, usage_by_id};

pub const VENDOR_ID: u16 = 0x342d;
pub const CONFIG_USAGE_PAGE: u16 = 0xff01;
pub const EVENT_USAGE_PAGE: u16 = 0xff00;
pub const REPORT_ID: u8 = 0x07;
pub const PROFILE_CHANGED_EVENT: u8 = 0xf1;

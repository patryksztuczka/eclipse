use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use eclipse_protocol::{
    Action, ColourSlot, Keymap, Layer, Layout, Model, PerKeyColours, Profile, ProfileSettings, Recording,
    Request, Timing, factory_keymap,
};
use rune::{AppHandle, Tray};

use crate::device::{Event, Worker, Write};
use crate::settings::{Role, Settings};
use crate::tester::Tester;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Searching,
    Connected,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identity {
    Known(&'static Model),
    Unknown(String),
}

impl Identity {
    pub fn of(model: Option<&'static Model>, product_string: &str) -> Identity {
        model.map_or_else(|| Identity::Unknown(product_string.to_owned()), Identity::Known)
    }

    pub fn name(&self) -> &str {
        match self {
            Identity::Known(model) => model.display_name,
            Identity::Unknown(product_string) => product_string,
        }
    }

    pub fn writable(&self) -> bool {
        matches!(self, Identity::Known(model) if model.checked)
    }

    pub fn layout(&self) -> Option<Layout> {
        match self {
            Identity::Known(model) => Some(model.layout),
            Identity::Unknown(_) => None,
        }
    }

    pub fn read_only_notice(&self) -> String {
        format!(
            "Eclipse has not been tested with {} yet, so it only reads it.",
            self.name()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    UncheckedModel(Identity),
    UncheckedCommand(u8),
}

impl Refusal {
    pub fn of(identity: &Identity, writes: &[Request]) -> Option<Refusal> {
        if !identity.writable() {
            return Some(Refusal::UncheckedModel(identity.clone()));
        }
        writes
            .iter()
            .find(|write| !write.checked())
            .map(|write| Refusal::UncheckedCommand(write.command()))
    }

    pub fn notice(&self) -> String {
        match self {
            Refusal::UncheckedModel(identity) => identity.read_only_notice(),
            Refusal::UncheckedCommand(command) => {
                format!("No keyboard has confirmed command {command:#04x} yet, so Eclipse does not send it.")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileState {
    pub base: Keymap,
    pub fn_layer: Keymap,
    pub settings: ProfileSettings,
}

impl ProfileState {
    pub fn keymap(&self, layer: Layer) -> &Keymap {
        match layer {
            Layer::Base => &self.base,
            Layer::Fn => &self.fn_layer,
        }
    }

    pub fn keymap_mut(&mut self, layer: Layer) -> &mut Keymap {
        match layer {
            Layer::Base => &mut self.base,
            Layer::Fn => &mut self.fn_layer,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub identity: Identity,
    pub firmware: u16,
    pub timing: Timing,
    pub active: Option<Profile>,
    pub profiles: [ProfileState; 3],
}

impl Snapshot {
    pub fn from_recording(identity: Identity, recording: &Recording) -> Option<Snapshot> {
        let read = |request: Request| recording.reply(&request);
        let profiles = Profile::ALL.map(|profile| {
            Some(ProfileState {
                base: read(Request::ReadKeymap(profile, Layer::Base))?.keymap(),
                fn_layer: read(Request::ReadKeymap(profile, Layer::Fn))?.keymap(),
                settings: read(Request::ReadSettings(profile))?.profile_settings(),
            })
        });
        let [Some(p1), Some(p2), Some(p3)] = profiles else {
            return None;
        };
        Some(Snapshot {
            identity,
            firmware: read(Request::ReadVersion)?.version().firmware,
            timing: read(Request::ReadTiming)?.timing(),
            active: read(Request::ReadActiveProfile)?.active_profile(),
            profiles: [p1, p2, p3],
        })
    }

    pub fn profile(&self, profile: Profile) -> &ProfileState {
        &self.profiles[profile.index()]
    }

    pub fn profile_mut(&mut self, profile: Profile) -> &mut ProfileState {
        &mut self.profiles[profile.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Keys,
    Lighting,
    Profiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Letters,
    Modifiers,
    Navigation,
    Function,
    Media,
    Mouse,
    Special,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Group::Modifiers,
        Group::Letters,
        Group::Navigation,
        Group::Function,
        Group::Media,
        Group::Mouse,
        Group::Special,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Group::Letters => "Letters & symbols",
            Group::Modifiers => "Modifiers",
            Group::Navigation => "Navigation",
            Group::Function => "F-keys",
            Group::Media => "Media",
            Group::Mouse => "Mouse",
            Group::Special => "Special",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PerKey {
    Reading,
    Read(Box<PerKeyColours>),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saving {
    Idle,
    Writing,
    Saved,
    Failed(String),
}

pub struct State {
    pub link: Link,
    pub snapshot: Option<Snapshot>,
    pub tab: Tab,
    pub editing: Profile,
    pub layer: Layer,
    pub selected: Option<usize>,
    pub group: Group,
    pub saving: Saving,
    pub notice: Option<String>,
    pub per_key: BTreeMap<(Profile, ColourSlot), PerKey>,
    pub tester: Tester,
    pub settings: Settings,
    pub worker: Option<Worker>,
    pub app: Option<AppHandle<State>>,
    pub tray: Arc<Mutex<Option<Tray>>>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("link", &self.link)
            .field("tab", &self.tab)
            .field("editing", &self.editing)
            .field("layer", &self.layer)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

pub const FIRST_PROFILE: Profile = Profile::ALL[0];

impl State {
    pub fn new(settings: Settings) -> Self {
        State {
            link: Link::Searching,
            snapshot: None,
            tab: Tab::Keys,
            editing: FIRST_PROFILE,
            layer: Layer::Base,
            selected: None,
            group: Group::Modifiers,
            saving: Saving::Idle,
            notice: None,
            per_key: BTreeMap::new(),
            tester: Tester::default(),
            settings,
            worker: None,
            app: None,
            tray: Arc::new(Mutex::new(None)),
        }
    }

    pub fn keymap(&self) -> Option<&Keymap> {
        self.snapshot
            .as_ref()
            .map(|s| s.profile(self.editing).keymap(self.layer))
    }

    pub fn role_shown(&self) -> Role {
        self.settings
            .role(self.editing)
            .unwrap_or_else(Role::of_this_computer)
    }

    pub fn action(&self, slot: usize) -> Option<Action> {
        self.keymap().and_then(|k| k.action(slot))
    }

    pub fn factory_action(&self, slot: usize) -> Option<Action> {
        self.keymap()
            .and_then(|k| factory_keymap(self.layer, k).action(slot))
    }

    pub fn is_changed(&self, slot: usize) -> bool {
        self.action(slot) != self.factory_action(slot)
    }

    pub fn writable(&self) -> bool {
        self.snapshot.as_ref().is_some_and(|s| s.identity.writable())
    }

    pub fn assign(&mut self, slot: usize, action: Action) {
        if !self.writable() {
            return;
        }
        let (editing, layer) = (self.editing, self.layer);
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        let keymap = snapshot.profile_mut(editing).keymap_mut(layer);
        if keymap.action(slot) == Some(action) || !keymap.set(slot, action) {
            return;
        }
        let keymap = keymap.clone();
        self.write_keymap(editing, layer, keymap);
    }

    pub fn replace_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        if !self.writable() {
            return;
        }
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        *snapshot.profile_mut(profile).keymap_mut(layer) = keymap.clone();
        self.write_keymap(profile, layer, keymap);
    }

    fn write_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        if let Some(worker) = &self.worker {
            self.saving = Saving::Writing;
            worker.write(Write::Keymap(profile, layer, Box::new(keymap)));
        }
    }

    pub fn write_settings(&mut self, profile: Profile, settings: ProfileSettings) {
        if !self.writable() {
            return;
        }
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        snapshot.profile_mut(profile).settings = settings.clone();
        if let Some(worker) = &self.worker {
            self.saving = Saving::Writing;
            worker.write(Write::Settings(profile, Box::new(settings)));
        }
    }

    pub fn select_profile(&mut self, profile: Profile) {
        if !self.writable() {
            return;
        }
        if let Some(worker) = &self.worker {
            worker.write(Write::Select(profile));
        }
    }

    pub fn colour_slot(&self) -> Option<ColourSlot> {
        self.snapshot
            .as_ref()
            .and_then(|s| s.profile(self.editing).settings.colour_slot())
    }

    pub fn read_per_key_colours(&mut self) {
        if self.tab != Tab::Lighting {
            return;
        }
        let (Some(slot), Some(worker)) = (self.colour_slot(), &self.worker) else {
            return;
        };
        let profile = self.editing;
        if self.per_key.contains_key(&(profile, slot)) {
            return;
        }
        worker.read_per_key_colours(profile, slot);
        self.per_key.insert((profile, slot), PerKey::Reading);
    }

    pub fn apply(&mut self, event: Event) {
        let problem = event.problem();
        match event {
            Event::Searching => {
                self.link = Link::Searching;
                self.snapshot = None;
                self.per_key.clear();
            }
            Event::Unavailable(reason) => self.link = Link::Failed(reason),
            Event::Connected(snapshot) => {
                self.link = Link::Connected;
                self.editing = snapshot.active.unwrap_or(FIRST_PROFILE);
                self.snapshot = Some(*snapshot);
                self.notice = None;
                self.per_key.clear();
            }
            Event::Unreadable(_) | Event::Lost(_) | Event::BackupFailed(_) => self.notice = problem,
            Event::WriteRefused(_) => self.saving = problem.map_or(Saving::Idle, Saving::Failed),
            Event::ActiveProfile(active) => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.active = active;
                }
            }
            Event::KeymapStored {
                profile,
                layer,
                keymap,
                ..
            } => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    *snapshot.profile_mut(profile).keymap_mut(layer) = keymap;
                }
                self.saving = problem.map_or(Saving::Saved, Saving::Failed);
            }
            Event::SettingsStored {
                profile, settings, ..
            } => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.profile_mut(profile).settings = settings;
                }
                self.saving = problem.map_or(Saving::Saved, Saving::Failed);
            }
            Event::PerKeyColours {
                profile,
                slot,
                colours,
            } => {
                let read = match colours {
                    Ok(colours) => PerKey::Read(Box::new(colours)),
                    Err(reason) => PerKey::Failed(reason),
                };
                self.per_key.insert((profile, slot), read);
            }
        }
    }

    pub fn active(&self) -> Option<Profile> {
        self.snapshot.as_ref().and_then(|s| s.active)
    }
}

#[cfg(test)]
mod tests {
    use eclipse_protocol::{Action, ColourSlot};

    use super::*;

    fn state() -> State {
        State::new(Settings::memory())
    }

    fn fixture_snapshot() -> Box<Snapshot> {
        Box::new(crate::fixture_snapshot(crate::FIXTURE_MODEL).unwrap_or_else(|| panic!("fixture snapshot")))
    }

    #[test]
    fn a_lost_keyboard_leaves_a_notice_until_it_connects_again() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        s.apply(Event::Lost("HID: device disconnected".into()));
        s.apply(Event::Searching);
        assert_eq!(
            s.notice.as_deref(),
            Some("Lost the keyboard: HID: device disconnected")
        );
        assert!(s.snapshot.is_none());
        s.apply(Event::Connected(fixture_snapshot()));
        assert_eq!(s.notice, None);
        assert_eq!(s.link, Link::Connected);
    }

    #[test]
    fn connecting_opens_the_profile_the_keyboard_uses() {
        let mut s = state();
        let snapshot = fixture_snapshot();
        assert_ne!(snapshot.active, Some(FIRST_PROFILE));
        let active = snapshot.active;
        s.apply(Event::Connected(snapshot));
        assert_eq!(Some(s.editing), active);
    }

    #[test]
    fn lighting_the_keyboard_did_not_keep_is_not_saved() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        let settings = fixture_snapshot().profile(FIRST_PROFILE).settings.clone();
        s.apply(Event::SettingsStored {
            profile: FIRST_PROFILE,
            settings: settings.clone(),
            verified: true,
        });
        assert_eq!(s.saving, Saving::Saved);
        s.apply(Event::SettingsStored {
            profile: FIRST_PROFILE,
            settings,
            verified: false,
        });
        assert!(matches!(s.saving, Saving::Failed(_)));
    }

    #[test]
    fn a_click_on_an_unchecked_model_changes_nothing() {
        let mut s = state();
        let unchecked = crate::fixture_snapshot("ALU87A Onionite V2 Stealth")
            .unwrap_or_else(|| panic!("fixture snapshot"));
        s.apply(Event::Connected(Box::new(unchecked.clone())));
        assert!(!s.writable());
        s.assign(0, Action::Key(0x04));
        s.select_profile(FIRST_PROFILE);
        assert_eq!(s.snapshot.as_ref(), Some(&unchecked));
        assert_eq!(s.saving, Saving::Idle);
    }

    #[test]
    fn a_failed_per_key_read_is_kept_until_the_keyboard_connects_again() {
        let mut s = state();
        s.apply(Event::Connected(fixture_snapshot()));
        let colour = ColourSlot::ALL[0];
        s.apply(Event::PerKeyColours {
            profile: FIRST_PROFILE,
            slot: colour,
            colours: Err("the keyboard answered command 0x8a for [1, 1, 2]".into()),
        });
        assert!(matches!(
            s.per_key.get(&(FIRST_PROFILE, colour)),
            Some(PerKey::Failed(_))
        ));
        s.apply(Event::Connected(fixture_snapshot()));
        assert!(s.per_key.is_empty());
    }

    #[test]
    fn an_unknown_keyboard_is_named_by_its_product_string_and_has_no_layout() {
        let identity = Identity::of(None, "DPKB_SOMETHING_NEW");
        assert_eq!(identity.name(), "DPKB_SOMETHING_NEW");
        assert_eq!(identity.layout(), None);
        assert!(!identity.writable());
    }
}

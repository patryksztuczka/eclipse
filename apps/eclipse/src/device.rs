use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eclipse_hid::{Bus, Error, Port, Transport};
use eclipse_protocol::{Keymap, Layer, Profile, ProfileSettings, Recording, Request};
use rune::AppHandle;

use crate::model::{Identity, Snapshot, State};
use crate::settings::AutoTarget;

const TICK: Duration = Duration::from_millis(700);

#[derive(Debug)]
enum Command {
    WriteKeymap(Profile, Layer, Box<Keymap>),
    WriteSettings(Profile, Box<ProfileSettings>),
    Select(Profile),
}

#[derive(Debug)]
pub enum Event {
    Searching,
    Unavailable(String),
    Connected(Box<Snapshot>),
    Unreadable(String),
    Lost(String),
    BackupFailed(String),
    ActiveProfile(Option<Profile>),
    WriteRefused(Identity),
    KeymapStored {
        profile: Profile,
        layer: Layer,
        keymap: Keymap,
        verified: bool,
    },
    SettingsStored {
        profile: Profile,
        settings: ProfileSettings,
        verified: bool,
    },
}

impl Event {
    pub fn problem(&self) -> Option<String> {
        match self {
            Event::Unavailable(reason) => Some(format!("The keyboard cannot be opened: {reason}")),
            Event::Unreadable(reason) => Some(format!("Could not read the keyboard: {reason}")),
            Event::Lost(reason) => Some(format!("Lost the keyboard: {reason}")),
            Event::BackupFailed(reason) => Some(format!("Could not write a backup: {reason}")),
            Event::WriteRefused(identity) => Some(identity.read_only_notice()),
            Event::KeymapStored {
                profile,
                layer,
                verified: false,
                ..
            } => Some(format!(
                "Profile {} kept a different {} keymap than the one written",
                profile.number(),
                match layer {
                    Layer::Base => "base",
                    Layer::Fn => "Fn",
                }
            )),
            Event::SettingsStored {
                profile,
                verified: false,
                ..
            } => Some(format!(
                "Profile {} kept different lighting than the one written",
                profile.number()
            )),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Worker {
    tx: Sender<Command>,
}

impl Worker {
    pub fn write_keymap(&self, profile: Profile, layer: Layer, keymap: Keymap) {
        self.send(Command::WriteKeymap(profile, layer, Box::new(keymap)));
    }

    pub fn write_settings(&self, profile: Profile, settings: ProfileSettings) {
        self.send(Command::WriteSettings(profile, Box::new(settings)));
    }

    pub fn select(&self, profile: Profile) {
        self.send(Command::Select(profile));
    }

    fn send(&self, command: Command) {
        if self.tx.send(command).is_err() {
            crate::log::line("The keyboard worker has stopped");
        }
    }
}

pub fn spawn(app: AppHandle<State>, target: AutoTarget, backups: Option<PathBuf>) -> Worker {
    let report = move |event: Event| {
        if let Some(problem) = event.problem() {
            crate::log::line(&problem);
        }
        app.update(move |s, tx| {
            let connected = matches!(event, Event::Connected(_));
            s.apply(event);
            crate::tray::refresh(s);
            if connected {
                tx.instant();
            }
        });
    };
    start(
        move || Bus::new().map(|bus| Session::new(bus, target, backups)),
        report,
    )
}

fn start<P: Port>(
    session: impl FnOnce() -> Result<Session<P>, Error> + Send + 'static,
    mut report: impl FnMut(Event) + Send + 'static,
) -> Worker {
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("eclipse-keyboard".into())
        .spawn(move || match session() {
            Ok(session) => session.run(&rx, &mut report),
            Err(e) => report(Event::Unavailable(e.to_string())),
        });
    if let Err(e) = spawned {
        crate::log::line(&format!("Could not start the keyboard worker: {e}"));
    }
    Worker { tx }
}

struct Session<P> {
    port: P,
    tick: Duration,
    target: AutoTarget,
    backups: Option<PathBuf>,
    backed_up: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Absence {
    Searching,
    Unavailable(String),
}

struct Connection<T> {
    keyboard: T,
    identity: Identity,
    active: Option<Profile>,
}

impl<P: Port> Session<P> {
    fn new(port: P, target: AutoTarget, backups: Option<PathBuf>) -> Self {
        Session {
            port,
            tick: TICK,
            target,
            backups,
            backed_up: false,
        }
    }

    fn run(mut self, rx: &Receiver<Command>, report: &mut impl FnMut(Event)) {
        let mut connection: Option<Connection<P::Transport>> = None;
        let mut shown: Option<Absence> = None;
        loop {
            let commands = match rx.recv_timeout(self.tick) {
                Ok(first) => coalesce(first, rx),
                Err(RecvTimeoutError::Timeout) => Vec::new(),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if let Some(open) = connection.as_mut() {
                let outcome = commands
                    .into_iter()
                    .try_for_each(|c| handle(open, c, report))
                    .and_then(|()| poll_active(open, report));
                if let Err(e) = outcome {
                    report(Event::Lost(e.to_string()));
                    connection = None;
                    shown = None;
                }
                continue;
            }
            let absence = match self.port.open() {
                Ok(Some(keyboard)) => {
                    match self.connect(&keyboard, report) {
                        Ok((identity, active)) => {
                            connection = Some(Connection {
                                keyboard,
                                identity,
                                active,
                            })
                        }
                        Err(e) => report(Event::Unreadable(e.to_string())),
                    }
                    continue;
                }
                Ok(None) => Absence::Searching,
                Err(e) => Absence::Unavailable(e.to_string()),
            };
            if shown.as_ref() != Some(&absence) {
                report(match &absence {
                    Absence::Searching => Event::Searching,
                    Absence::Unavailable(reason) => Event::Unavailable(reason.clone()),
                });
                shown = Some(absence);
            }
        }
    }

    fn connect(
        &mut self,
        keyboard: &P::Transport,
        report: &mut impl FnMut(Event),
    ) -> Result<(Identity, Option<Profile>), Error> {
        let (mut snapshot, recording) = read_all(keyboard)?;
        let backup = match &self.backups {
            Some(dir) if !self.backed_up => write_backup(dir, &recording),
            _ => Ok(()),
        };
        self.backed_up = true;
        if let Some(target) = self.target.get()
            && snapshot.identity.writable()
            && snapshot.active != Some(target)
        {
            keyboard.send(&Request::SelectProfile(target))?;
            snapshot.active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
        }
        let identity = snapshot.identity.clone();
        let active = snapshot.active;
        report(Event::Connected(Box::new(snapshot)));
        if let Err(e) = backup {
            report(Event::BackupFailed(e.to_string()));
        }
        Ok((identity, active))
    }
}

fn poll_active<T: Transport>(
    connection: &mut Connection<T>,
    report: &mut impl FnMut(Event),
) -> Result<(), Error> {
    let active = connection
        .keyboard
        .send(&Request::ReadActiveProfile)?
        .active_profile();
    if active != connection.active {
        connection.active = active;
        report(Event::ActiveProfile(active));
    }
    Ok(())
}

fn handle<T: Transport>(
    connection: &mut Connection<T>,
    command: Command,
    report: &mut impl FnMut(Event),
) -> Result<(), Error> {
    if !connection.identity.writable() {
        report(Event::WriteRefused(connection.identity.clone()));
        return Ok(());
    }
    let keyboard = &connection.keyboard;
    match command {
        Command::WriteKeymap(profile, layer, keymap) => {
            keyboard.send(&Request::WriteKeymap(profile, layer, keymap.clone()))?;
            let stored = keyboard.send(&Request::ReadKeymap(profile, layer))?.keymap();
            let verified = stored.changed_slots(&keymap).is_empty();
            report(Event::KeymapStored {
                profile,
                layer,
                keymap: stored,
                verified,
            });
        }
        Command::WriteSettings(profile, settings) => {
            keyboard.send(&Request::WriteSettings(settings.clone()))?;
            let stored = keyboard.send(&Request::ReadSettings(profile))?.profile_settings();
            let verified = stored.lighting() == settings.lighting();
            report(Event::SettingsStored {
                profile,
                settings: stored,
                verified,
            });
        }
        Command::Select(profile) => {
            keyboard.send(&Request::SelectProfile(profile))?;
            let active = keyboard.send(&Request::ReadActiveProfile)?.active_profile();
            connection.active = active;
            report(Event::ActiveProfile(active));
        }
    }
    Ok(())
}

fn coalesce(first: Command, rx: &Receiver<Command>) -> Vec<Command> {
    let mut commands = vec![first];
    commands.extend(rx.try_iter());
    let mut kept: Vec<Command> = Vec::with_capacity(commands.len());
    for command in commands.into_iter().rev() {
        let superseded = kept.iter().any(|later| same_target(later, &command));
        if !superseded {
            kept.push(command);
        }
    }
    kept.reverse();
    kept
}

fn same_target(a: &Command, b: &Command) -> bool {
    match (a, b) {
        (Command::WriteKeymap(p1, l1, _), Command::WriteKeymap(p2, l2, _)) => p1 == p2 && l1 == l2,
        (Command::WriteSettings(p1, _), Command::WriteSettings(p2, _)) => p1 == p2,
        (Command::Select(_), Command::Select(_)) => true,
        _ => false,
    }
}

fn read_all(keyboard: &impl Transport) -> Result<(Snapshot, Recording), Error> {
    let mut recording = Recording::default();
    for (name, request) in Recording::reads() {
        recording.push(name, keyboard.send(&request)?);
    }
    let identity = Identity::of(keyboard.model(), keyboard.product_string());
    let snapshot = Snapshot::from_recording(identity, &recording).ok_or(Error::NotConnected)?;
    Ok((snapshot, recording))
}

fn write_backup(dir: &Path, recording: &Recording) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    std::fs::write(dir.join(format!("eclipse-{stamp}.replies")), recording.to_text())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Receiver;

    use eclipse_hid::sim::SimulatedPort;
    use eclipse_protocol::{Action, Effect, Lighting, MODELS, Model, Rgb, Simulator, key_by_id};

    use super::*;
    use crate::settings::Settings;

    const WAIT: Duration = Duration::from_secs(5);

    fn fixture() -> Recording {
        Recording::parse(crate::FIXTURE).unwrap_or_else(|e| panic!("fixture: {e}"))
    }

    fn fixture_snapshot() -> Snapshot {
        crate::fixture_snapshot(crate::FIXTURE_MODEL)
            .unwrap_or_else(|| panic!("the fixture holds every read"))
    }

    fn model(hardware_name: &str) -> &'static Model {
        MODELS
            .iter()
            .find(|m| m.hardware_name == hardware_name)
            .unwrap_or_else(|| panic!("{hardware_name} is a known model"))
    }

    fn profile(n: u8) -> Profile {
        Profile::new(n).unwrap_or_else(|| panic!("profile {n}"))
    }

    fn slot(id: &str) -> usize {
        key_by_id(id).unwrap_or_else(|| panic!("key {id}")).slot
    }

    struct Rig {
        port: SimulatedPort,
        worker: Worker,
        events: Receiver<Event>,
    }

    impl Rig {
        fn start(target: AutoTarget, backups: Option<PathBuf>) -> Rig {
            Rig::start_as(crate::FIXTURE_MODEL, target, backups)
        }

        fn start_as(hardware_name: &str, target: AutoTarget, backups: Option<PathBuf>) -> Rig {
            let simulator = Simulator::from_recording(&fixture())
                .unwrap_or_else(|| panic!("the fixture holds every read"));
            let port = SimulatedPort::plugged_in(simulator, model(hardware_name));
            let (tx, events) = mpsc::channel();
            let session_port = port.clone();
            let worker = start(
                move || {
                    Ok(Session {
                        tick: Duration::from_millis(1),
                        ..Session::new(session_port, target, backups)
                    })
                },
                move |event| {
                    tx.send(event).ok();
                },
            );
            Rig { port, worker, events }
        }

        fn connected() -> Rig {
            let rig = Rig::start(AutoTarget::default(), None);
            rig.connection();
            rig
        }

        fn next(&self) -> Event {
            self.events
                .recv_timeout(WAIT)
                .unwrap_or_else(|e| panic!("no event from the worker: {e}"))
        }

        fn connection(&self) -> Snapshot {
            match self.next() {
                Event::Connected(snapshot) => *snapshot,
                other => panic!("expected Connected, got {other:?}"),
            }
        }

        fn quiet_for(&self, time: Duration) -> Vec<Event> {
            let mut events = Vec::new();
            while let Ok(event) = self.events.recv_timeout(time) {
                events.push(event);
            }
            events
        }
    }

    fn remapped(n: u8, layer: Layer, id: &str, action: Action) -> Keymap {
        let mut keymap = fixture_snapshot().profile(profile(n)).keymap(layer).clone();
        assert!(keymap.set(slot(id), action));
        keymap
    }

    #[test]
    fn connecting_reports_what_the_keyboard_stores() {
        let rig = Rig::start(AutoTarget::default(), None);
        assert_eq!(rig.connection(), fixture_snapshot());
    }

    #[test]
    fn auto_switch_selects_the_profile_of_this_computer_on_connect() {
        let mut settings = Settings::memory();
        settings.set_auto_switch(true);
        let target = settings.target().get();
        assert!(target.is_some());
        assert_ne!(target, fixture_snapshot().active);
        let rig = Rig::start(settings.target(), None);
        assert_eq!(rig.connection().active, target);
    }

    #[test]
    fn a_written_keymap_is_read_back_and_verified() {
        let rig = Rig::connected();
        let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(0xe3));
        rig.worker.write_keymap(profile(1), Layer::Base, keymap.clone());
        match rig.next() {
            Event::KeymapStored {
                profile: p,
                layer: Layer::Base,
                keymap: stored,
                verified: true,
            } if p == profile(1) => assert_eq!(stored, keymap),
            other => panic!("expected a verified keymap, got {other:?}"),
        }
    }

    #[test]
    fn a_keymap_write_the_keyboard_ignores_is_reported_unverified() {
        let rig = Rig::connected();
        rig.port.ignore_next_write();
        let keymap = remapped(2, Layer::Fn, "KeyQ", Action::Key(0x04));
        rig.worker.write_keymap(profile(2), Layer::Fn, keymap);
        match rig.next() {
            Event::KeymapStored {
                keymap: stored,
                verified: false,
                ..
            } => assert_eq!(&stored, fixture_snapshot().profile(profile(2)).keymap(Layer::Fn)),
            other => panic!("expected an unverified keymap, got {other:?}"),
        }
    }

    fn solid(n: u8) -> (ProfileSettings, Lighting) {
        let settings = fixture_snapshot().profile(profile(n)).settings.clone();
        let solid = Lighting {
            effect: Effect::SOLID,
            rainbow: false,
            color: Rgb::new(10, 20, 30),
            direction: None,
            ..settings.lighting()
        };
        (settings.with_lighting(&solid, 5), solid)
    }

    #[test]
    fn written_lighting_is_read_back_and_verified() {
        let rig = Rig::connected();
        let (settings, solid) = solid(3);
        rig.worker.write_settings(profile(3), settings);
        match rig.next() {
            Event::SettingsStored {
                profile: p,
                settings,
                verified: true,
            } if p == profile(3) => assert_eq!(settings.lighting(), solid),
            other => panic!("expected verified lighting, got {other:?}"),
        }
    }

    #[test]
    fn a_lighting_write_the_keyboard_ignores_is_reported_unverified() {
        let rig = Rig::connected();
        rig.port.ignore_next_write();
        let (settings, _) = solid(1);
        rig.worker.write_settings(profile(1), settings);
        match rig.next() {
            Event::SettingsStored {
                settings,
                verified: false,
                ..
            } => assert_eq!(settings, fixture_snapshot().profile(profile(1)).settings),
            other => panic!("expected unverified lighting, got {other:?}"),
        }
    }

    #[test]
    fn writes_to_one_keymap_queued_together_store_only_the_last() {
        let rig = Rig::connected();
        let last = remapped(1, Layer::Base, "AltLeft", Action::Key(0x06));
        {
            let _frozen = rig.port.freeze();
            thread::sleep(Duration::from_millis(50));
            for usage in [0x04, 0x05] {
                let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(usage));
                rig.worker.write_keymap(profile(1), Layer::Base, keymap);
            }
            rig.worker.write_keymap(profile(1), Layer::Base, last.clone());
        }
        let stored: Vec<Keymap> = rig
            .quiet_for(Duration::from_millis(200))
            .into_iter()
            .filter_map(|event| match event {
                Event::KeymapStored { keymap, .. } => Some(keymap),
                _ => None,
            })
            .collect();
        assert_eq!(stored, vec![last]);
    }

    #[test]
    fn selecting_a_profile_reports_it_active() {
        let rig = Rig::connected();
        rig.worker.select(profile(1));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(1)));
    }

    const UNCHECKED: &str = "ALU87A Onionite V2 Stealth";

    fn stored_keymap(rig: &Rig, n: u8, layer: Layer) -> Keymap {
        let keyboard = rig
            .port
            .clone()
            .open()
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("the keyboard is plugged in"));
        keyboard
            .send(&Request::ReadKeymap(profile(n), layer))
            .unwrap_or_else(|e| panic!("read: {e}"))
            .keymap()
    }

    #[test]
    fn an_unchecked_model_is_read_but_its_writes_are_refused() {
        let rig = Rig::start_as(UNCHECKED, AutoTarget::default(), None);
        let snapshot = rig.connection();
        assert_eq!(snapshot.identity, Identity::Known(model(UNCHECKED)));
        assert_eq!(snapshot.profiles, fixture_snapshot().profiles);
        let keymap = remapped(1, Layer::Base, "AltLeft", Action::Key(0xe3));
        rig.worker.write_keymap(profile(1), Layer::Base, keymap);
        match rig.next() {
            Event::WriteRefused(identity) => assert_eq!(
                Event::WriteRefused(identity).problem().as_deref(),
                Some("Eclipse has not been tested with Onionite V2 Stealth yet, so it only reads it.")
            ),
            other => panic!("expected a refused write, got {other:?}"),
        }
        rig.worker.select(profile(1));
        assert!(matches!(rig.next(), Event::WriteRefused(_)));
        assert_eq!(
            &stored_keymap(&rig, 1, Layer::Base),
            fixture_snapshot().profile(profile(1)).keymap(Layer::Base)
        );
        assert!(rig.quiet_for(Duration::from_millis(50)).is_empty());
    }

    #[test]
    fn auto_switch_leaves_an_unchecked_model_on_its_profile() {
        let mut settings = Settings::memory();
        settings.set_auto_switch(true);
        assert_ne!(settings.target().get(), fixture_snapshot().active);
        let rig = Rig::start_as(UNCHECKED, settings.target(), None);
        assert_eq!(rig.connection().active, fixture_snapshot().active);
    }

    #[test]
    fn a_profile_changed_on_the_keyboard_is_noticed() {
        let rig = Rig::connected();
        let mut other_program = rig.port.clone();
        let keyboard = other_program
            .open()
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("the keyboard is plugged in"));
        keyboard
            .send(&Request::SelectProfile(profile(2)))
            .unwrap_or_else(|e| panic!("select: {e}"));
        assert!(matches!(rig.next(), Event::ActiveProfile(Some(p)) if p == profile(2)));
    }

    #[test]
    fn an_unplugged_keyboard_is_lost_then_searched_for_then_found_again() {
        let rig = Rig::connected();
        rig.port.unplug();
        assert!(matches!(rig.next(), Event::Lost(_)));
        assert!(matches!(rig.next(), Event::Searching));
        rig.port.plug_in();
        assert_eq!(rig.connection(), fixture_snapshot());
    }

    fn take_backups(dir: &Path) -> Vec<Vec<String>> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| {
                let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
                std::fs::remove_file(entry.path()).ok();
                sorted_lines(&text)
            })
            .collect()
    }

    fn sorted_lines(text: &str) -> Vec<String> {
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        lines.sort();
        lines
    }

    #[test]
    fn a_backup_that_cannot_be_written_is_reported_after_connecting() {
        let file = std::env::temp_dir().join(format!("eclipse-not-a-folder-{}", std::process::id()));
        std::fs::write(&file, "").ok();
        let rig = Rig::start(AutoTarget::default(), Some(file.join("backups")));
        rig.connection();
        let event = rig.next();
        std::fs::remove_file(&file).ok();
        assert!(matches!(event, Event::BackupFailed(_)), "{event:?}");
    }

    #[test]
    fn only_the_first_connection_writes_a_backup() {
        let dir = std::env::temp_dir().join(format!("eclipse-backup-test-{}", std::process::id()));
        let rig = Rig::start(AutoTarget::default(), Some(dir.clone()));
        rig.connection();
        assert_eq!(take_backups(&dir), vec![sorted_lines(crate::FIXTURE)]);
        rig.port.unplug();
        assert!(matches!(rig.next(), Event::Lost(_)));
        assert!(matches!(rig.next(), Event::Searching));
        rig.port.plug_in();
        rig.connection();
        let later = take_backups(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(later, Vec::<Vec<String>>::new());
    }
}

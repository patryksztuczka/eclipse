use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use onionite_hid::{Bus, Error, Keyboard, Port, Transport};
use onionite_protocol::{Keymap, Layer, LightingRecord, Profile, Recording, Request};
use rune::AppHandle;

use crate::model::{Link, Saving, Snapshot, State};
use crate::settings::AutoTarget;

const TICK: Duration = Duration::from_millis(700);

#[derive(Debug)]
enum Command {
    WriteKeymap(Profile, Layer, Box<Keymap>),
    WriteLighting(Profile, Box<LightingRecord>),
    Select(Profile),
}

#[derive(Debug, Clone)]
pub struct Worker {
    tx: Sender<Command>,
}

impl Worker {
    pub fn write_keymap(&self, profile: Profile, layer: Layer, keymap: Keymap) {
        self.send(Command::WriteKeymap(profile, layer, Box::new(keymap)));
    }

    pub fn write_lighting(&self, profile: Profile, record: LightingRecord) {
        self.send(Command::WriteLighting(profile, Box::new(record)));
    }

    pub fn select(&self, profile: Profile) {
        self.send(Command::Select(profile));
    }

    fn send(&self, command: Command) {
        if self.tx.send(command).is_err() {
            eprintln!("onionite: the keyboard worker has stopped");
        }
    }
}

pub fn spawn(app: AppHandle<State>, target: AutoTarget, backups: Option<PathBuf>) -> Worker {
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("onionite-keyboard".into())
        .spawn(move || {
            Session {
                app,
                target,
                backups,
                backed_up: false,
            }
            .run(&rx)
        });
    if let Err(e) = spawned {
        eprintln!("onionite: could not start the keyboard worker: {e}");
    }
    Worker { tx }
}

struct Session {
    app: AppHandle<State>,
    target: AutoTarget,
    backups: Option<PathBuf>,
    backed_up: bool,
}

impl Session {
    fn run(mut self, rx: &Receiver<Command>) {
        let mut bus = match Bus::new() {
            Ok(bus) => bus,
            Err(e) => {
                let message = e.to_string();
                self.app.update(move |s, _| s.link = Link::Failed(message));
                return;
            }
        };
        let mut keyboard: Option<Keyboard> = None;
        let mut searching_shown = false;
        loop {
            let commands = match rx.recv_timeout(TICK) {
                Ok(first) => coalesce(first, rx),
                Err(RecvTimeoutError::Timeout) => Vec::new(),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if let Some(kb) = &keyboard {
                let outcome = commands
                    .into_iter()
                    .try_for_each(|c| self.handle(kb, c))
                    .and_then(|()| self.poll_active(kb));
                if let Err(e) = outcome {
                    eprintln!("onionite: lost the keyboard: {e}");
                    keyboard = None;
                    searching_shown = false;
                }
                continue;
            }
            match bus.open() {
                Ok(Some(kb)) => match self.connect(&kb) {
                    Ok(()) => keyboard = Some(kb),
                    Err(e) => eprintln!("onionite: could not read the keyboard: {e}"),
                },
                Ok(None) if !searching_shown => {
                    searching_shown = true;
                    self.app.update(|s, _| {
                        s.link = Link::Searching;
                        s.snapshot = None;
                        crate::tray::refresh(s);
                    });
                }
                Ok(None) => {}
                Err(e) => {
                    let message = e.to_string();
                    self.app.update(move |s, _| s.link = Link::Failed(message));
                }
            }
        }
    }

    fn connect(&mut self, kb: &Keyboard) -> Result<(), Error> {
        let (mut snapshot, recording) = read_all(kb)?;
        if !self.backed_up {
            self.backed_up = true;
            if let Some(dir) = &self.backups
                && let Err(e) = write_backup(dir, &recording)
            {
                eprintln!("onionite: could not write a backup: {e}");
            }
        }
        if let Some(target) = self.target.get()
            && snapshot.active != Some(target)
        {
            kb.send(&Request::SelectProfile(target))?;
            snapshot.active = kb.send(&Request::ReadActiveProfile)?.active_profile();
        }
        self.app.update(move |s, tx| {
            s.link = Link::Connected;
            s.snapshot = Some(snapshot);
            crate::tray::refresh(s);
            tx.instant();
        });
        Ok(())
    }

    fn poll_active(&self, kb: &Keyboard) -> Result<(), Error> {
        let active = kb.send(&Request::ReadActiveProfile)?.active_profile();
        self.app.update_if(move |s, _| {
            let Some(snapshot) = s.snapshot.as_mut() else {
                return false;
            };
            if snapshot.active == active {
                return false;
            }
            snapshot.active = active;
            crate::tray::refresh(s);
            true
        });
        Ok(())
    }

    fn handle(&self, kb: &Keyboard, command: Command) -> Result<(), Error> {
        match command {
            Command::WriteKeymap(profile, layer, keymap) => {
                kb.send(&Request::WriteKeymap(profile, layer, keymap.clone()))?;
                let stored = kb.send(&Request::ReadKeymap(profile, layer))?.keymap();
                let matches = stored.changed_slots(&keymap).is_empty();
                self.app.update(move |s, _| {
                    if let Some(snapshot) = s.snapshot.as_mut() {
                        *snapshot.profile_mut(profile).keymap_mut(layer) = stored;
                    }
                    s.saving = if matches {
                        Saving::Saved
                    } else {
                        Saving::Failed("the keyboard kept a different keymap".into())
                    };
                });
            }
            Command::WriteLighting(profile, record) => {
                kb.send(&Request::WriteLighting(record))?;
                let stored = kb.send(&Request::ReadLighting(profile))?.lighting_record();
                self.app.update(move |s, _| {
                    if let Some(snapshot) = s.snapshot.as_mut() {
                        snapshot.profile_mut(profile).lighting = stored;
                    }
                    s.saving = Saving::Saved;
                });
            }
            Command::Select(profile) => {
                kb.send(&Request::SelectProfile(profile))?;
                let active = kb.send(&Request::ReadActiveProfile)?.active_profile();
                self.app.update(move |s, _| {
                    if let Some(snapshot) = s.snapshot.as_mut() {
                        snapshot.active = active;
                    }
                    crate::tray::refresh(s);
                });
            }
        }
        Ok(())
    }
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
        (Command::WriteLighting(p1, _), Command::WriteLighting(p2, _)) => p1 == p2,
        (Command::Select(_), Command::Select(_)) => true,
        _ => false,
    }
}

pub fn read_all(kb: &Keyboard) -> Result<(Snapshot, Recording), Error> {
    let mut recording = Recording::default();
    for (name, request) in Recording::reads() {
        recording.push(name, kb.send(&request)?);
    }
    let snapshot = Snapshot::from_recording(&recording).ok_or(Error::NotConnected)?;
    Ok((snapshot, recording))
}

fn write_backup(dir: &Path, recording: &Recording) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    std::fs::write(dir.join(format!("onionite-{stamp}.replies")), recording.to_text())
}

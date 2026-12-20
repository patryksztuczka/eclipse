use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use onionite_hid::{Bus, Error, Keyboard};
use onionite_protocol::{Keymap, Layer, LightingRecord, Profile, Reply, Request};
use rune::AppHandle;

use crate::model::{Link, ProfileState, Saving, Snapshot, State};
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
        let (mut snapshot, replies) = read_all(kb)?;
        if !self.backed_up {
            self.backed_up = true;
            if let Some(dir) = &self.backups
                && let Err(e) = write_backup(dir, &replies)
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

pub fn read_all(kb: &Keyboard) -> Result<(Snapshot, Vec<(String, Reply)>), Error> {
    let mut replies = Vec::new();
    let mut ask = |name: String, request: Request| -> Result<Reply, Error> {
        let reply = kb.send(&request)?;
        replies.push((name, reply.clone()));
        Ok(reply)
    };
    let firmware = ask("ver".into(), Request::ReadVersion)?.version().firmware;
    let timing = ask("time".into(), Request::ReadTiming)?.timing();
    let active = ask("cur".into(), Request::ReadActiveProfile)?.active_profile();
    let mut profiles = Vec::with_capacity(3);
    for profile in Profile::ALL {
        let n = profile.number();
        let lighting = ask(format!("p{n}"), Request::ReadLighting(profile))?.lighting_record();
        let base = ask(format!("p{n}k1"), Request::ReadKeymap(profile, Layer::Base))?.keymap();
        let fn_layer = ask(format!("p{n}k2"), Request::ReadKeymap(profile, Layer::Fn))?.keymap();
        profiles.push(ProfileState {
            base,
            fn_layer,
            lighting,
        });
    }
    let profiles: [ProfileState; 3] = profiles.try_into().map_err(|_| Error::NotConnected)?;
    Ok((
        Snapshot {
            firmware,
            timing,
            active,
            profiles,
        },
        replies,
    ))
}

pub fn parse_replies(text: &str) -> Vec<(String, Reply)> {
    text.lines()
        .filter_map(|line| {
            let (name, hex) = line.split_once(' ')?;
            let bytes: Option<Vec<u8>> = (0..hex.len())
                .step_by(2)
                .map(|i| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()))
                .collect();
            Some((name.to_owned(), Reply::from_report(&bytes?).ok()?))
        })
        .collect()
}

pub fn snapshot_from(replies: &[(String, Reply)]) -> Option<Snapshot> {
    let find = |name: &str| replies.iter().find(|(n, _)| n == name).map(|(_, r)| r);
    let profiles = Profile::ALL.map(|profile| {
        let n = profile.number();
        Some(ProfileState {
            base: find(&format!("p{n}k1"))?.keymap(),
            fn_layer: find(&format!("p{n}k2"))?.keymap(),
            lighting: find(&format!("p{n}"))?.lighting_record(),
        })
    });
    let [Some(p1), Some(p2), Some(p3)] = profiles else {
        return None;
    };
    Some(Snapshot {
        firmware: find("ver")?.version().firmware,
        timing: find("time")?.timing(),
        active: find("cur")?.active_profile(),
        profiles: [p1, p2, p3],
    })
}

fn write_backup(dir: &Path, replies: &[(String, Reply)]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut text = String::new();
    for (name, reply) in replies {
        text.push_str(name);
        text.push_str(" 07");
        text.extend(reply.as_bytes().iter().map(|byte| format!("{byte:02x}")));
        text.push('\n');
    }
    std::fs::write(dir.join(format!("onionite-{stamp}.replies")), text)
}

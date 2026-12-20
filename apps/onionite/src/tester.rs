use std::collections::VecDeque;

use rune::{Mods, PhysicalInput, PhysicalKeyCode, Tx};

use crate::model::State;

const KEEP: usize = 14;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stroke {
    pub code: String,
    pub text: Option<String>,
    pub mods: String,
}

#[derive(Debug, Default)]
pub struct Tester {
    pub strokes: VecDeque<Stroke>,
    pub held: Vec<String>,
}

impl Tester {
    pub fn record(&mut self, code: String, text: Option<String>, mods: Mods, pressed: bool, repeat: bool) {
        if !pressed {
            self.held.retain(|held| *held != code);
            return;
        }
        if !self.held.contains(&code) {
            self.held.push(code.clone());
        }
        if repeat {
            return;
        }
        let text = text.filter(|t| t.chars().any(|c| !c.is_control()));
        self.strokes.push_front(Stroke {
            code,
            text,
            mods: mods_label(mods),
        });
        self.strokes.truncate(KEEP);
    }

    pub fn clear(&mut self) {
        self.strokes.clear();
        self.held.clear();
    }
}

pub fn code_name(key: PhysicalKeyCode) -> String {
    let name = format!("{key:?}");
    match name.as_str() {
        "SuperLeft" => "MetaLeft".into(),
        "SuperRight" => "MetaRight".into(),
        _ => name,
    }
}

fn mods_label(mods: Mods) -> String {
    let mac = cfg!(target_os = "macos");
    let mut parts = Vec::new();
    if mods.ctrl {
        parts.push(if mac { "⌃" } else { "Ctrl" });
    }
    if mods.alt {
        parts.push(if mac { "⌥" } else { "Alt" });
    }
    if mods.shift {
        parts.push(if mac { "⇧" } else { "Shift" });
    }
    if mods.logo {
        parts.push(if mac { "⌘" } else { "Win" });
    }
    parts.join(if mac { "" } else { "+" })
}

pub fn on_input(s: &mut State, input: &PhysicalInput, _: &mut Tx) -> bool {
    match input {
        PhysicalInput::Key {
            key,
            mods,
            pressed,
            repeat,
            text,
            ..
        } => {
            s.tester
                .record(code_name(*key), text.clone(), *mods, *pressed, *repeat);
            !(cfg!(target_os = "macos") && mods.cmd)
        }
        PhysicalInput::Modifiers(_) => false,
        PhysicalInput::FocusLost => {
            s.tester.held.clear();
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_is_logged_once_and_released_keys_stop_glowing() {
        let mut tester = Tester::default();
        tester.record("AltRight".into(), Some("ą".into()), Mods::NONE, true, false);
        tester.record("AltRight".into(), Some("ą".into()), Mods::NONE, true, true);
        assert_eq!(tester.strokes.len(), 1);
        assert_eq!(tester.held, vec!["AltRight".to_owned()]);
        tester.record("AltRight".into(), None, Mods::NONE, false, false);
        assert!(tester.held.is_empty());
    }

    #[test]
    fn control_characters_are_not_shown_as_text() {
        let mut tester = Tester::default();
        tester.record("Enter".into(), Some("\r".into()), Mods::NONE, true, false);
        assert_eq!(tester.strokes[0].text, None);
    }
}

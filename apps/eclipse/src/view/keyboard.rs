use eclipse_protocol::{Action, KEYS, Layer, Layout, PerKeyColours, Rgb, key_by_id, usage_by_id};
use rune::{El, TextStyle, el, text};

use crate::labels;
use crate::model::State;
use crate::settings::Role;
use crate::tester;
use crate::theme::{Palette, rgb};
use crate::view::widgets::{self, BODY};

pub const UNIT: f32 = 52.0;
const GAP: f32 = 5.0;
const WIDTH_UNITS: f32 = 18.25;
const HEIGHT_UNITS: f32 = 6.25;
const PAD: f32 = 16.0;
const TINT: f32 = 0.16;

const LEGEND: TextStyle = TextStyle::new(11.5, 550.0);
const LEGEND_SMALL: TextStyle = TextStyle::new(9.5, 550.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cap {
    pub id: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
}

fn run(out: &mut Vec<Cap>, ids: &[&'static str], x: f32, y: f32) {
    for (i, id) in ids.iter().enumerate() {
        out.push(Cap {
            id,
            x: x + i as f32,
            y,
            w: 1.0,
        });
    }
}

fn one(out: &mut Vec<Cap>, id: &'static str, x: f32, y: f32, w: f32) {
    out.push(Cap { id, x, y, w });
}

pub fn caps() -> Vec<Cap> {
    let mut c = Vec::with_capacity(KEYS.len());
    one(&mut c, "Escape", 0.0, 0.0, 1.0);
    run(&mut c, &["F1", "F2", "F3", "F4"], 2.0, 0.0);
    run(&mut c, &["F5", "F6", "F7", "F8"], 6.5, 0.0);
    run(&mut c, &["F9", "F10", "F11", "F12"], 11.0, 0.0);
    run(&mut c, &["PrintScreen", "ScrollLock", "Pause"], 15.25, 0.0);
    let y = 1.25;
    run(
        &mut c,
        &[
            "Backquote",
            "Digit1",
            "Digit2",
            "Digit3",
            "Digit4",
            "Digit5",
            "Digit6",
            "Digit7",
            "Digit8",
            "Digit9",
            "Digit0",
            "Minus",
            "Equal",
        ],
        0.0,
        y,
    );
    one(&mut c, "Backspace", 13.0, y, 2.0);
    run(&mut c, &["Insert", "Home", "PageUp"], 15.25, y);
    let y = 2.25;
    one(&mut c, "Tab", 0.0, y, 1.5);
    run(
        &mut c,
        &[
            "KeyQ",
            "KeyW",
            "KeyE",
            "KeyR",
            "KeyT",
            "KeyY",
            "KeyU",
            "KeyI",
            "KeyO",
            "KeyP",
            "BracketLeft",
            "BracketRight",
        ],
        1.5,
        y,
    );
    one(&mut c, "Backslash", 13.5, y, 1.5);
    run(&mut c, &["Delete", "End", "PageDown"], 15.25, y);
    let y = 3.25;
    one(&mut c, "CapsLock", 0.0, y, 1.75);
    run(
        &mut c,
        &[
            "KeyA",
            "KeyS",
            "KeyD",
            "KeyF",
            "KeyG",
            "KeyH",
            "KeyJ",
            "KeyK",
            "KeyL",
            "Semicolon",
            "Quote",
        ],
        1.75,
        y,
    );
    one(&mut c, "Enter", 12.75, y, 2.25);
    let y = 4.25;
    one(&mut c, "ShiftLeft", 0.0, y, 2.25);
    run(
        &mut c,
        &[
            "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash",
        ],
        2.25,
        y,
    );
    one(&mut c, "ShiftRight", 12.25, y, 2.75);
    one(&mut c, "ArrowUp", 16.25, y, 1.0);
    let y = 5.25;
    one(&mut c, "ControlLeft", 0.0, y, 1.25);
    one(&mut c, "MetaLeft", 1.25, y, 1.25);
    one(&mut c, "AltLeft", 2.5, y, 1.25);
    one(&mut c, "Space", 3.75, y, 6.25);
    one(&mut c, "AltRight", 10.0, y, 1.25);
    one(&mut c, "Fn", 11.25, y, 1.25);
    one(&mut c, "ContextMenu", 12.5, y, 1.25);
    one(&mut c, "ControlRight", 13.75, y, 1.25);
    run(&mut c, &["ArrowLeft", "ArrowDown", "ArrowRight"], 15.25, y);
    c
}

pub fn width() -> f32 {
    WIDTH_UNITS * UNIT - GAP + PAD * 2.0
}

pub fn height() -> f32 {
    HEIGHT_UNITS * UNIT - GAP + PAD * 2.0
}

pub fn held_slots(s: &State) -> Vec<usize> {
    s.tester.held.iter().flat_map(|code| sent_by(s, code)).collect()
}

pub fn sent_by(s: &State, code: &str) -> Vec<usize> {
    let active = s
        .snapshot
        .as_ref()
        .and_then(|snap| snap.active.map(|a| snap.profile(a)));
    tester::locate(
        &tester::names(code),
        active.map(|p| p.keymap(Layer::Base)),
        active.map(|p| p.keymap(Layer::Fn)),
    )
}

pub fn on_layout(s: &State, p: Palette, draw: impl FnOnce() -> El) -> El {
    match s.snapshot.as_ref().and_then(|snap| snap.identity.layout()) {
        Some(Layout::Ansi87) => draw(),
        Some(Layout::Iso87) | None => widgets::card("no-board", p).w_full().child(
            text("Eclipse cannot draw this keyboard's layout yet, so it shows no keys here.")
                .key("text")
                .font(BODY)
                .color(p.muted)
                .wrap(),
        ),
    }
}

fn frame(p: Palette, caps: impl IntoIterator<Item = El>) -> El {
    el().key("keyboard")
        .size(width(), height())
        .radius(18.0)
        .fill(p.panel)
        .border(1.0, p.line)
        .shadow(10.0, 30.0, rune::oklcha(0.0, 0.0, 0.0, 0.35))
        .children(caps)
}

pub fn view(s: &State, p: Palette) -> El {
    let held = held_slots(s);
    let connected = s.snapshot.is_some();
    frame(
        p,
        caps().into_iter().filter_map(|cap| {
            let key = key_by_id(cap.id)?;
            Some(keycap(s, p, cap, key.slot, held.contains(&key.slot), connected))
        }),
    )
}

pub fn colours(p: Palette, role: Role, colours: Option<&PerKeyColours>) -> El {
    frame(
        p,
        caps().into_iter().filter_map(|cap| {
            let key = key_by_id(cap.id)?;
            Some(lit_cap(p, role, cap, colours.and_then(|c| c.colour(key.slot))))
        }),
    )
}

fn lit_cap(p: Palette, role: Role, cap: Cap, colour: Option<Rgb>) -> El {
    let name = physical_label(cap.id);
    let legend = usage_by_id(cap.id).map_or_else(|| name.clone(), |u| labels::cap(Action::Key(u.code), role));
    let long = legend.chars().count() as f32 > cap.w * 4.5;
    let w = cap.w * UNIT - GAP;
    let lit = colour.filter(|c| *c != Rgb::new(0, 0, 0));
    let face = el()
        .key(cap.id)
        .absolute(PAD + cap.x * UNIT, PAD + cap.y * UNIT)
        .size(w, UNIT - GAP)
        .radius(8.0)
        .padding(7.0)
        .label(match colour {
            Some(c) => format!("{name}: #{:02x}{:02x}{:02x}", c.r, c.g, c.b),
            None => name.clone(),
        })
        .child(
            text(legend)
                .key("legend")
                .font(if long { LEGEND_SMALL } else { LEGEND })
                .color(p.text)
                .truncate(),
        );
    match lit {
        Some(c) => face
            .fill(p.cap.mix(rgb(c), TINT))
            .border(1.0, p.cap_edge.mix(rgb(c), 0.5))
            .child(
                el().key("led")
                    .absolute(7.0, UNIT - GAP - 9.0)
                    .size(w - 14.0, 3.0)
                    .radius(1.5)
                    .fill(rgb(c)),
            ),
        None => face.fill(p.cap).border(1.0, p.cap_edge),
    }
}

fn keycap(s: &State, p: Palette, cap: Cap, slot: usize, held: bool, connected: bool) -> El {
    let action = s.action(slot);
    let changed = connected && s.is_changed(slot);
    let selected = s.selected == Some(slot);
    let role = s.role_shown();
    let legend = action.map_or_else(|| physical_label(cap.id), |a| labels::cap(a, role));
    let long = legend.chars().count() as f32 > cap.w * 4.5;
    let (fill, edge) = if selected {
        (p.accent_soft, p.accent)
    } else if held {
        (p.cap_hover, p.glow)
    } else {
        (p.cap, p.cap_edge)
    };
    let name = action.map_or_else(|| physical_label(cap.id), |a| labels::describe(a, role));
    el().key(cap.id)
        .absolute(PAD + cap.x * UNIT, PAD + cap.y * UNIT)
        .size(cap.w * UNIT - GAP, UNIT - GAP)
        .radius(8.0)
        .fill(fill)
        .border(if selected || held { 2.0 } else { 1.0 }, edge)
        .hover_fill(if selected { p.accent_soft } else { p.cap_hover })
        .role("button")
        .label(format!("{}: {name}", physical_label(cap.id)))
        .checked(selected)
        .help(match action.and_then(labels::note) {
            Some(note) => format!("{name}. {note}"),
            None => name,
        })
        .on_press(crate::view::widgets::press(move |s: &mut State| {
            s.selected = if s.selected == Some(slot) {
                None
            } else {
                Some(slot)
            };
            if let Some(action) = s.action(slot) {
                s.group = crate::view::keys::group_of(action);
            }
        }))
        .padding(7.0)
        .child(
            text(legend)
                .key("legend")
                .font(if long { LEGEND_SMALL } else { LEGEND })
                .color(if changed { p.accent_text } else { p.text })
                .truncate(),
        )
        .child(if changed {
            el().key("changed")
                .absolute(cap.w * UNIT - GAP - 13.0, 6.0)
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(p.accent)
        } else {
            el().key("changed").size(0.0, 0.0)
        })
}

pub fn physical_label(id: &str) -> String {
    match id {
        "Fn" => "Fn".into(),
        "ContextMenu" => "Menu".into(),
        _ => usage_by_id(id).map_or_else(|| id.to_owned(), |u| u.label.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_physical_key_has_exactly_one_cap() {
        let caps = caps();
        assert_eq!(caps.len(), KEYS.len());
        for key in KEYS {
            assert_eq!(caps.iter().filter(|c| c.id == key.id).count(), 1, "{}", key.id);
        }
    }

    #[test]
    fn no_two_caps_overlap() {
        let caps = caps();
        for (i, a) in caps.iter().enumerate() {
            for b in &caps[i + 1..] {
                let overlap = a.y == b.y && a.x < b.x + b.w && b.x < a.x + a.w;
                assert!(!overlap, "{} overlaps {}", a.id, b.id);
            }
        }
    }

    #[test]
    fn rows_end_on_the_same_edge() {
        let caps = caps();
        let right = |id: &str| caps.iter().find(|c| c.id == id).map(|c| c.x + c.w);
        assert_eq!(right("Backspace"), Some(15.0));
        assert_eq!(right("Backslash"), Some(15.0));
        assert_eq!(right("Enter"), Some(15.0));
        assert_eq!(right("ShiftRight"), Some(15.0));
        assert_eq!(right("ControlRight"), Some(15.0));
    }
}

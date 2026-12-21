use std::f32::consts::{FRAC_PI_2, PI};

use eclipse_protocol::{Action, ConsumerCode, KEYS, Layer, Layout, key_by_id, usage_by_id};
use rune::{Color, El, Icon, TextStyle, col, el, icon, text};

use crate::labels;
use crate::model::State;
use crate::presets;
use crate::settings::Role;
use crate::tester;
use crate::theme::{self, Palette};
use crate::view::widgets::{self, BODY};

const GAP: f32 = 4.0;
pub const WIDTH_UNITS: f32 = 18.25;
const HEIGHT_UNITS: f32 = 6.0;
const PAD_X: f32 = 18.0;
const PAD_TOP: f32 = 16.0;
const PAD_BOTTOM: f32 = 20.0;
const FN_ROW_GAP: f32 = 8.0;
const LARGEST_UNIT: f32 = 44.0;

const LEGEND: TextStyle = TextStyle::new(10.0, 600.0).lh(12.0);
const LEGEND_TIGHT: TextStyle = TextStyle::new(9.0, 600.0).lh(12.0).tracking(-0.18);
const SUBLEGEND: TextStyle = TextStyle::new(7.5, 500.0).lh(9.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Board {
    pub unit: f32,
}

impl Board {
    pub fn fitting(width: f32) -> Board {
        Board {
            unit: ((width - PAD_X * 2.0 + GAP) / WIDTH_UNITS).min(LARGEST_UNIT),
        }
    }

    pub fn width(self) -> f32 {
        WIDTH_UNITS * self.unit - GAP + PAD_X * 2.0
    }

    pub fn height(self) -> f32 {
        HEIGHT_UNITS * self.unit - GAP + FN_ROW_GAP + PAD_TOP + PAD_BOTTOM
    }

    fn left(self, cap: Cap) -> f32 {
        PAD_X + cap.x * self.unit
    }

    fn top(self, cap: Cap) -> f32 {
        if cap.y == 0.0 {
            PAD_TOP
        } else {
            PAD_TOP + (cap.y - 0.25) * self.unit + FN_ROW_GAP
        }
    }

    fn size(self, cap: Cap) -> (f32, f32) {
        (cap.w * self.unit - GAP, self.unit - GAP)
    }
}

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

fn frame(board: Board, caps: impl IntoIterator<Item = El>) -> El {
    let look = theme::case();
    look.shadows
        .into_iter()
        .fold(
            el().key("keyboard")
                .size(board.width(), board.height())
                .radius(18.0)
                .fill(look.fill)
                .linear_gradient(PI, look.stops),
            El::box_shadow,
        )
        .children(caps)
}

pub fn view(s: &State, board: Board) -> El {
    let held = held_slots(s);
    let connected = s.snapshot.is_some();
    frame(
        board,
        caps().into_iter().filter_map(|cap| {
            let key = key_by_id(cap.id)?;
            Some(keycap(
                s,
                board,
                cap,
                key.slot,
                held.contains(&key.slot),
                connected,
            ))
        }),
    )
}

pub struct Light {
    pub colour: Option<Color>,
    pub label: String,
}

pub fn lit(role: Role, board: Board, strength: f32, light: impl Fn(Cap, usize) -> Light) -> El {
    frame(
        board,
        caps().into_iter().filter_map(|cap| {
            let key = key_by_id(cap.id)?;
            let light = light(cap, key.slot);
            let legend = factory_legend(cap, role);
            let (w, h) = board.size(cap);
            let tight = tight(board, cap, &legend);
            let glow = light.colour.map_or(Glow::None, |c| Glow::Lit(c, strength));
            Some(
                wall(w, h, false, glow, Legend::Text(legend), tight)
                    .key(cap.id)
                    .absolute(board.left(cap), board.top(cap))
                    .label(light.label),
            )
        }),
    )
}

pub fn resting(role: Role, board: Board, light: impl Fn(&str) -> bool) -> El {
    frame(
        board,
        caps().into_iter().map(|cap| {
            let legend = factory_legend(cap, role);
            let (w, h) = board.size(cap);
            let tight = tight(board, cap, &legend);
            wall(w, h, light(cap.id), Glow::None, Legend::Text(legend), tight)
                .key(cap.id)
                .absolute(board.left(cap), board.top(cap))
        }),
    )
}

fn factory_legend(cap: Cap, role: Role) -> String {
    usage_by_id(cap.id).map_or_else(
        || physical_label(cap.id),
        |u| labels::cap(Action::Key(u.code), role),
    )
}

const LEGEND_ADVANCE: f32 = 5.6;
const FACE_INSET: f32 = 22.0;

fn tight(board: Board, cap: Cap, legend: &str) -> bool {
    legend.chars().count() as f32 * LEGEND_ADVANCE > board.size(cap).0 - FACE_INSET
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Glow {
    None,
    Selected,
    Held,
    Lit(Color, f32),
}

enum Legend {
    Text(String),
    Glyph(&'static Icon, String),
}

fn glyph(action: Action, role: Role) -> Option<&'static Icon> {
    let mac = role == Role::Mac;
    Some(match action {
        a if mac && a == presets::BRIGHTNESS_DOWN => &widgets::SUN_SMALL,
        a if mac && a == presets::BRIGHTNESS_UP => &widgets::SUN_LARGE,
        a if mac && a == presets::MISSION_CONTROL => &widgets::MISSION_CONTROL,
        a if mac && a == presets::SPOTLIGHT => &widgets::SEARCH,
        a if mac && a == presets::DICTATION => &widgets::MIC,
        a if mac && a == presets::DO_NOT_DISTURB => &widgets::MOON,
        Action::Consumer(ConsumerCode::PREVIOUS) => &widgets::PREVIOUS,
        Action::Consumer(ConsumerCode::NEXT) => &widgets::NEXT,
        Action::Consumer(ConsumerCode::PLAY_PAUSE) => &widgets::PLAY_PAUSE,
        Action::Consumer(ConsumerCode::STOP) => &widgets::STOP,
        Action::Consumer(ConsumerCode::MUTE) => &widgets::MUTE,
        Action::Consumer(ConsumerCode::VOLUME_DOWN) => &widgets::VOLUME_DOWN,
        Action::Consumer(ConsumerCode::VOLUME_UP) => &widgets::VOLUME_UP,
        _ => return None,
    })
}

fn wall(w: f32, h: f32, light: bool, glow: Glow, legend: Legend, tight: bool) -> El {
    let look = theme::cap_look(light);
    let lamp = match glow {
        Glow::Lit(colour, strength) => Some(theme::lamp(colour, strength)),
        Glow::None | Glow::Selected | Glow::Held => None,
    };
    let ink = lamp.as_ref().map_or(look.legend, |l| l.legend);
    let (fw, fh) = (w - 10.0, h - 10.0);
    let face = look
        .face_shadows
        .into_iter()
        .fold(
            el().key("face")
                .size(fw, fh)
                .radius(6.0)
                .pt(4.0)
                .px(if tight { 4.0 } else { 6.0 })
                .fill(look.face[1])
                .gradient(look.face[0], look.face[1])
                .radial_gradient(
                    [0.5, 0.7],
                    [fw * 0.7, fh * 0.6],
                    [(0.0, look.sheen), (1.0, look.sheen.alpha(0.0))],
                )
                .clip_rounded(6.0),
            El::box_shadow,
        )
        .child(match legend {
            Legend::Text(legend) => lamp.iter().flat_map(|l| l.legend_glow).fold(
                text(legend)
                    .key("legend")
                    .font(if tight { LEGEND_TIGHT } else { LEGEND })
                    .color(ink),
                |t, (blur, colour)| t.text_shadow(0.0, 0.0, blur, colour),
            ),
            Legend::Glyph(glyph, sub) => col()
                .key("legend")
                .w_full()
                .h_full()
                .pb(3.0)
                .items_center()
                .child(icon(glyph, 13.0).color(ink))
                .child(el().key("gap").grow(1.0))
                .child(text(sub).key("sublegend").font(SUBLEGEND).color(ink.alpha(0.55))),
        });
    let corona = match glow {
        Glow::None => Vec::new(),
        Glow::Selected => theme::selected_corona().to_vec(),
        Glow::Held => theme::held_corona().to_vec(),
        Glow::Lit(..) => lamp.map(|l| l.shadows.to_vec()).unwrap_or_default(),
    };
    look.wall_shadows
        .into_iter()
        .chain(corona)
        .fold(
            el().size(w, h)
                .radius(8.0)
                .pt(2.0)
                .px(5.0)
                .fill(look.fill)
                .linear_gradient(PI, look.wall),
            El::box_shadow,
        )
        .child(
            el().key("sides")
                .absolute(0.0, 0.0)
                .size(w, h)
                .radius(8.0)
                .linear_gradient(FRAC_PI_2, look.sides),
        )
        .child(face)
}

fn keycap(s: &State, board: Board, cap: Cap, slot: usize, held: bool, connected: bool) -> El {
    let action = s.action(slot);
    let light = connected && s.is_changed(slot);
    let selected = s.selected == Some(slot);
    let role = s.role_shown();
    let legend = action.map_or_else(|| physical_label(cap.id), |a| labels::cap(a, role));
    let glow = if selected {
        Glow::Selected
    } else if held {
        Glow::Held
    } else {
        Glow::None
    };
    let name = action.map_or_else(|| physical_label(cap.id), |a| labels::describe(a, role));
    let (w, h) = board.size(cap);
    let tight = tight(board, cap, &legend);
    let legend = match action.and_then(|a| glyph(a, role)) {
        Some(glyph) => Legend::Glyph(glyph, physical_label(cap.id)),
        None => Legend::Text(legend),
    };
    wall(w, h, light, glow, legend, tight)
        .key(cap.id)
        .absolute(board.left(cap), board.top(cap))
        .hover_brightness(1.25)
        .press_offset(0.0, 1.0)
        .role("button")
        .label(format!("{}: {name}", physical_label(cap.id)))
        .checked(selected)
        .help(match action.and_then(|a| labels::note(a, role)) {
            Some(note) => format!("{name}. {note}"),
            None => name,
        })
        .on_press(widgets::press(move |s: &mut State| {
            s.selected = if s.selected == Some(slot) {
                None
            } else {
                Some(slot)
            };
            if let Some(action) = s.action(slot) {
                s.group = labels::group_of(action, s.role_shown());
            }
        }))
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

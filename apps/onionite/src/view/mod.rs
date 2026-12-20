pub mod keyboard;
pub mod keys;
pub mod lighting;
pub mod profiles;
pub mod widgets;

use onionite_protocol::Profile;
use rune::{Cx, El, ScrollSpec, col, row, text};

use crate::model::{Link, Saving, State, Tab};
use crate::theme::{Palette, palette};
use widgets::{BODY, HERO, SMALL};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    cx.keyboard_focus_only();
    let p = palette();
    col()
        .key(widgets::ROOT)
        .w_full()
        .h_full()
        .fill(p.bg)
        .focusable(true)
        .focus_on_press()
        .on_physical_input(crate::tester::on_input)
        .child(header(s, p))
        .child(
            col()
                .key("page")
                .w_full()
                .grow(1.0)
                .min_w(0.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(
                    col()
                        .key("content")
                        .w_full()
                        .px(28.0)
                        .py(20.0)
                        .gap(16.0)
                        .child(notice(s, p))
                        .child(match s.tab {
                            Tab::Keys if s.snapshot.is_none() => waiting(s, p),
                            Tab::Keys => keys::view(s, p),
                            Tab::Lighting => lighting::view(s, p),
                            Tab::Profiles => profiles::view(s, p),
                        }),
                ),
        )
}

fn header(s: &State, p: Palette) -> El {
    row()
        .key("header")
        .w_full()
        .h(64.0)
        .px(28.0)
        .gap(20.0)
        .items_center()
        .fill(p.panel)
        .border(1.0, p.line)
        .child(text("Onionite").key("brand").font(HERO).color(p.text))
        .child(widgets::segmented(
            "tabs",
            [
                (Tab::Keys, "Keys"),
                (Tab::Lighting, "Lighting"),
                (Tab::Profiles, "Profiles"),
            ]
            .into_iter()
            .map(|(tab, label)| {
                let f: Box<dyn Fn(&mut State)> = Box::new(move |s: &mut State| s.tab = tab);
                (label.to_owned(), s.tab == tab, f)
            })
            .collect(),
            p,
        ))
        .child(row().key("spacer").grow(1.0))
        .child(saving(s, p))
        .child(link(s, p))
}

fn link(s: &State, p: Palette) -> El {
    let (label, color) = match (&s.link, &s.snapshot) {
        (Link::Connected, Some(snapshot)) => {
            let fw = snapshot.firmware;
            (
                format!("Onionite V2 · firmware {:x}.{:02x}", fw >> 8, fw & 0xff),
                p.good,
            )
        }
        (Link::Failed(_), _) => ("Keyboard unavailable".to_owned(), p.bad),
        _ => ("Looking for the keyboard…".to_owned(), p.warn),
    };
    widgets::badge("link", label, color, p)
}

fn saving(s: &State, p: Palette) -> El {
    let (label, color) = match &s.saving {
        Saving::Idle => return row().key("saving"),
        Saving::Writing => ("Saving…", p.warn),
        Saving::Saved => ("Saved on the keyboard", p.good),
        Saving::Failed(_) => ("Not saved", p.bad),
    };
    let badge = widgets::badge("saving", label, color, p);
    match &s.saving {
        Saving::Failed(why) => badge.help(why.clone()),
        _ => badge,
    }
}

fn notice(s: &State, p: Palette) -> El {
    let message = match (&s.notice, &s.link) {
        (Some(message), _) => message.clone(),
        (None, Link::Failed(why)) => format!("The keyboard could not be opened: {why}"),
        (None, _) => return row().key("notice"),
    };
    row()
        .key("notice")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.bad)
        .child(text(message).key("text").font(BODY).color(p.text).wrap())
}

pub fn waiting(s: &State, p: Palette) -> El {
    let detail = match &s.link {
        Link::Failed(_) => "Onionite cannot talk to USB devices right now. See the message above.",
        _ => "Plug in the Onionite V2 with its USB cable. It shows up here within a second.",
    };
    col()
        .key("waiting")
        .w_full()
        .h(420.0)
        .gap(18.0)
        .center()
        .child(keyboard::view(s, p).opacity(0.35))
        .child(text(detail).key("detail").font(BODY).color(p.muted))
}

pub fn profile_picker(s: &State, p: Palette) -> El {
    let active = s.active();
    row()
        .key("profile-picker")
        .gap(6.0)
        .children(Profile::ALL.into_iter().map(|profile| {
            let name = s.settings.profile_name(profile);
            let live = active == Some(profile);
            widgets::chip(
                format!("profile-{}", profile.number()),
                if live { format!("{name}  ●") } else { name },
                s.editing == profile,
                p,
                move |s: &mut State| {
                    s.editing = profile;
                },
            )
            .help(if live {
                "Active on the keyboard right now"
            } else {
                "Edit this profile"
            })
        }))
        .child(if s.snapshot.is_some() && active != Some(s.editing) {
            let editing = s.editing;
            widgets::button(
                "use-profile",
                "Use on keyboard",
                false,
                p,
                move |s: &mut State| s.select_profile(editing),
            )
        } else {
            text("").key("use-profile").font(SMALL)
        })
}

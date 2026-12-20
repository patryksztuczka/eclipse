pub mod keyboard;
pub mod keys;
pub mod lighting;
pub mod profiles;
pub mod widgets;

use eclipse_protocol::Profile;
use rune::{Align, Cx, El, ScrollSpec, col, el, row, text};

use crate::model::{Link, Saving, State, Tab};
use crate::theme::{Palette, palette};
use widgets::{BODY, HERO, SMALL, TITLE};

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
        .child(header(s, p, cx.titlebar_inset()))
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
                        .children(read_only(s, p))
                        .child(match s.tab {
                            _ if s.snapshot.is_none() => waiting(s, p),
                            Tab::Keys => keys::view(s, p),
                            Tab::Lighting => lighting::view(s, p),
                            Tab::Profiles => profiles::view(s, p),
                        }),
                ),
        )
}

fn header(s: &State, p: Palette, traffic_lights: f32) -> El {
    row()
        .key("header")
        .w_full()
        .h(64.0)
        .px(28.0)
        .pl(28.0_f32.max(traffic_lights + 16.0))
        .gap(20.0)
        .items_center()
        .fill(p.panel)
        .border(1.0, p.line)
        .child(text("Eclipse").key("brand").font(HERO).color(p.text))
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
                format!(
                    "{} · firmware {:x}.{:02x}",
                    snapshot.identity.name(),
                    fw >> 8,
                    fw & 0xff
                ),
                if snapshot.identity.writable() {
                    p.good
                } else {
                    p.warn
                },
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

fn read_only(s: &State, p: Palette) -> Option<El> {
    let snapshot = s.snapshot.as_ref().filter(|snap| !snap.identity.writable())?;
    let notice = row()
        .key("read-only")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.warn)
        .child(
            text(snapshot.identity.read_only_notice())
                .key("text")
                .font(BODY)
                .color(p.text)
                .wrap(),
        );
    Some(notice)
}

pub fn waiting(s: &State, p: Palette) -> El {
    let (title, detail) = match &s.link {
        Link::Failed(_) => (
            "Eclipse cannot reach USB devices",
            "The reason is in the message above. Quit Eclipse and open it again; if that does not help, restart the computer.",
        ),
        _ => (
            "Connect your Dark Project keyboard",
            "Plug the keyboard into this computer with its USB cable. Eclipse finds it on its own, and your keys, lighting and profiles open here.",
        ),
    };
    let searching = !matches!(s.link, Link::Failed(_));
    col().key("waiting").w_full().min_h(520.0).center().child(
        col()
            .key("empty")
            .w(460.0)
            .gap(14.0)
            .items_center()
            .child(plugged_out(searching, p))
            .child(el().key("air").size(0.0, 6.0))
            .child(
                text(title)
                    .key("title")
                    .font(TITLE)
                    .color(p.text)
                    .align(Align::Center),
            )
            .child(
                text(detail)
                    .key("detail")
                    .w_full()
                    .font(BODY)
                    .color(p.muted)
                    .align(Align::Center)
                    .wrap(),
            )
            .child(if searching {
                hints(p)
            } else {
                el().key("hints").size(0.0, 0.0)
            }),
    )
}

fn plugged_out(searching: bool, p: Palette) -> El {
    let caps = |key: &str, widths: &[f32]| {
        row()
            .key(key.to_owned())
            .w_full()
            .gap(4.0)
            .children(widths.iter().enumerate().map(|(i, w)| {
                let cap = el()
                    .key(format!("cap-{i}"))
                    .size(*w, 11.0)
                    .radius(3.0)
                    .fill(p.cap)
                    .border(1.0, p.cap_edge);
                if i + 1 == widths.len() { cap.grow(1.0) } else { cap }
            }))
    };
    let keys = |lead: f32, units: usize| [vec![lead], vec![11.0; units], vec![11.0]].concat();
    col()
        .key("art")
        .items_center()
        .child(
            el().key("plug")
                .size(22.0, 14.0)
                .radius(4.0)
                .fill(p.raised)
                .border(1.0, p.cap_edge),
        )
        .child(el().key("gap").size(0.0, 8.0))
        .child(el().key("cable").size(2.0, 34.0).fill(p.cap_edge))
        .child(
            col()
                .key("board")
                .w(276.0)
                .padding(12.0)
                .gap(4.0)
                .radius(12.0)
                .fill(p.panel)
                .border(1.0, p.line)
                .child(
                    row()
                        .key("leds")
                        .w_full()
                        .gap(4.0)
                        .child(row().key("spacer").grow(1.0))
                        .child(widgets::dot("led", if searching { p.warn } else { p.bad })),
                )
                .child(caps("r1", &keys(11.0, 15)))
                .child(caps("r2", &keys(18.0, 13)))
                .child(caps("r3", &keys(22.0, 12)))
                .child(caps("r4", &keys(29.0, 11)))
                .child(caps("r5", &[16.0, 16.0, 16.0, 110.0, 16.0, 16.0, 16.0, 11.0])),
        )
}

fn hints(p: Palette) -> El {
    widgets::card("hints", p)
        .w_full()
        .gap(10.0)
        .child(widgets::overline("If it does not show up", p))
        .children(
            [
                "Use a data cable. Some USB-C cables only charge.",
                "Plug it straight into the computer rather than into a hub or a monitor.",
                "Unplug it, wait a moment and plug it back in.",
            ]
            .into_iter()
            .enumerate()
            .map(|(i, hint)| {
                row()
                    .key(format!("hint-{i}"))
                    .w_full()
                    .gap(10.0)
                    .child(
                        text(format!("{}", i + 1))
                            .key("n")
                            .w(14.0)
                            .font(SMALL)
                            .color(p.faint),
                    )
                    .child(
                        text(hint)
                            .key("t")
                            .grow(1.0)
                            .min_w(0.0)
                            .font(BODY)
                            .color(p.text)
                            .wrap(),
                    )
            }),
        )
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

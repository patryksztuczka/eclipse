use rune::{El, Icon, TextStyle, Tx, col, el, row, text};

use crate::model::State;
use crate::theme::Palette;

pub const SMALL: TextStyle = TextStyle::new(11.5, 500.0);
pub const BODY: TextStyle = TextStyle::new(13.0, 400.0);
pub const STRONG: TextStyle = TextStyle::new(13.0, 600.0);
pub const HEADING: TextStyle = TextStyle::new(15.0, 650.0);
pub const TITLE: TextStyle = TextStyle::new(18.0, 650.0);
pub const HERO: TextStyle = TextStyle::new(22.0, 700.0);
pub const OVERLINE: TextStyle = TextStyle::new(10.5, 650.0);
pub const ROOT: &str = "window";

pub static GEAR: Icon = Icon {
    name: "gear",
    view: 16.0,
    body: r#"<path d="M12.64 6.41 L14.50 6.87 L14.50 9.13 L12.64 9.59 L12.40 10.16 L13.40 11.80 L11.80 13.40 L10.16 12.40 L9.59 12.64 L9.13 14.50 L6.87 14.50 L6.41 12.64 L5.84 12.40 L4.20 13.40 L2.60 11.80 L3.60 10.16 L3.36 9.59 L1.50 9.13 L1.50 6.87 L3.36 6.41 L3.60 5.84 L2.60 4.20 L4.20 2.60 L5.84 3.60 L6.41 3.36 L6.87 1.50 L9.13 1.50 L9.59 3.36 L10.16 3.60 L11.80 2.60 L13.40 4.20 L12.40 5.84 Z" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/><circle cx="8" cy="8" r="2.2" fill="none" stroke="currentColor" stroke-width="1.2"/>"#,
};

pub static CHEVRON_DOWN: Icon = Icon {
    name: "chevron-down",
    view: 16.0,
    body: r#"<path d="M4.5 6.5 L8 10 L11.5 6.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub fn press(f: impl Fn(&mut State) + 'static) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s: &mut State, tx: &mut Tx| {
        f(s);
        settle(s, tx);
    }
}

pub fn settle(s: &mut State, tx: &mut Tx) {
    s.read_per_key_colours();
    if s.dialog.is_none() {
        tx.focus(ROOT, false);
    }
}

pub const MONO: TextStyle = TextStyle::new(12.0, 500.0).mono();

pub fn chip(
    key: String,
    label: impl Into<String>,
    on: bool,
    p: Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let label = label.into();
    row()
        .key(key)
        .role("button")
        .label(label.clone())
        .checked(on)
        .h(30.0)
        .px(12.0)
        .center()
        .radius(8.0)
        .fill(if on { p.accent_soft } else { p.raised })
        .border(1.0, if on { p.accent } else { p.line })
        .hover_border(if on { p.accent } else { p.cap_edge })
        .hover_fill(if on { p.accent_soft } else { p.cap_hover })
        .on_press(press(f))
        .child(
            text(label)
                .font(SMALL)
                .color(if on { p.accent_text } else { p.text }),
        )
}

pub fn button(
    key: &str,
    label: impl Into<String>,
    primary: bool,
    p: Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    let look = if primary { Look::Primary } else { Look::Plain };
    styled_button(key, label.into(), look, p).on_press(press(f))
}

pub fn destructive_button(
    key: &str,
    label: impl Into<String>,
    p: Palette,
    f: impl Fn(&mut State) + 'static,
) -> El {
    styled_button(key, label.into(), Look::Destructive, p).on_press(press(f))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Primary,
    Plain,
    Destructive,
}

fn styled_button(key: &str, label: String, look: Look, p: Palette) -> El {
    let (fill, edge, hover, ink) = match look {
        Look::Primary => (p.accent, p.accent, p.accent_text, p.bg),
        Look::Plain => (p.raised, p.line, p.cap_hover, p.text),
        Look::Destructive => (p.raised, p.bad, p.cap_hover, p.bad),
    };
    row()
        .key(key.to_owned())
        .role("button")
        .label(label.clone())
        .h(32.0)
        .px(14.0)
        .center()
        .radius(8.0)
        .fill(fill)
        .border(1.0, edge)
        .hover_fill(hover)
        .child(text(label).font(STRONG).color(ink))
}

pub type Segment = (String, bool, Box<dyn Fn(&mut State)>);

pub fn segmented(key: &str, items: Vec<Segment>, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .role("radiogroup")
        .padding(3.0)
        .gap(2.0)
        .radius(10.0)
        .fill(p.panel)
        .border(1.0, p.line)
        .children(items.into_iter().enumerate().map(|(i, (label, on, f))| {
            row()
                .key(format!("{key}-{i}"))
                .role("radio")
                .label(label.clone())
                .checked(on)
                .h(28.0)
                .px(14.0)
                .center()
                .radius(7.0)
                .fill(if on { p.raised } else { p.panel })
                .border(1.0, if on { p.line } else { p.panel })
                .hover_fill(p.raised)
                .on_press(press(move |s: &mut State| f(s)))
                .child(text(label).font(SMALL).color(if on { p.text } else { p.muted }))
        }))
}

pub fn toggle(key: &str, on: bool, p: Palette, f: impl Fn(&mut State) + 'static) -> El {
    el().key(key.to_owned())
        .role("switch")
        .checked(on)
        .size(40.0, 24.0)
        .radius(12.0)
        .fill(if on { p.accent } else { p.line })
        .on_press(press(f))
        .child(
            el().key("knob")
                .absolute(if on { 19.0 } else { 3.0 }, 3.0)
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(p.text),
        )
}

pub fn dialog(key: &str, title: &str, width: f32, body: El, p: Palette) -> El {
    el().key("backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .fill(p.scrim)
        .child(
            col()
                .key(key.to_owned())
                .role("dialog")
                .label(title.to_owned())
                .modal(true, |s: &mut State| s.close_dialog())
                .w(width)
                .padding(24.0)
                .gap(18.0)
                .radius(16.0)
                .fill(p.panel)
                .border(1.0, p.line)
                .shadow(12.0, 40.0, p.scrim)
                .child(body),
        )
}

pub fn setting(key: &str, title: &str, detail: &str, control: El, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .gap(16.0)
        .items_center()
        .child(
            col()
                .key("words")
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title.to_owned()).key("title").font(STRONG).color(p.text))
                .child(
                    text(detail.to_owned())
                        .key("detail")
                        .font(SMALL)
                        .color(p.muted)
                        .wrap(),
                ),
        )
        .child(control)
}

pub fn card(key: &str, p: Palette) -> El {
    col()
        .key(key.to_owned())
        .padding(18.0)
        .gap(12.0)
        .radius(14.0)
        .fill(p.panel)
        .border(1.0, p.line)
}

pub fn overline(label: &str, p: Palette) -> El {
    text(label.to_uppercase()).font(OVERLINE).color(p.faint)
}

pub fn dot(key: &str, color: rune::Color) -> El {
    el().key(key.to_owned()).size(8.0, 8.0).radius(4.0).fill(color)
}

pub fn badge(key: &str, label: impl Into<String>, color: rune::Color, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .h(22.0)
        .px(8.0)
        .gap(6.0)
        .items_center()
        .radius(11.0)
        .fill(p.raised)
        .child(dot("dot", color))
        .child(text(label.into()).font(SMALL).color(p.muted))
}

use rune::{El, TextStyle, Tx, col, el, row, text};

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

pub fn press(f: impl Fn(&mut State) + 'static) -> impl Fn(&mut State, &mut Tx) + 'static {
    move |s: &mut State, tx: &mut Tx| {
        f(s);
        s.read_per_key_colours();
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
    let label = label.into();
    row()
        .key(key.to_owned())
        .role("button")
        .label(label.clone())
        .h(32.0)
        .px(14.0)
        .center()
        .radius(8.0)
        .fill(if primary { p.accent } else { p.raised })
        .border(1.0, if primary { p.accent } else { p.line })
        .hover_fill(if primary { p.accent_text } else { p.cap_hover })
        .on_press(press(f))
        .child(
            text(label)
                .font(STRONG)
                .color(if primary { p.bg } else { p.text }),
        )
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

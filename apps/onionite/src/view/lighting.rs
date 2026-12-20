use onionite_protocol::{Effect, Lighting, MAX_LEVEL, Rgb};
use rune::{El, col, el, row, text};

use crate::model::State;
use crate::theme::Palette;
use crate::view::widgets::{self, BODY, SMALL};

const SWATCHES: [(&str, Rgb); 9] = [
    ("Red", Rgb::new(255, 0, 0)),
    ("Orange", Rgb::new(255, 96, 0)),
    ("Amber", Rgb::new(255, 190, 0)),
    ("Green", Rgb::new(0, 255, 40)),
    ("Cyan", Rgb::new(0, 220, 255)),
    ("Blue", Rgb::new(0, 60, 255)),
    ("Purple", Rgb::new(150, 0, 255)),
    ("Pink", Rgb::new(255, 0, 140)),
    ("White", Rgb::new(255, 255, 255)),
];

fn change(s: &mut State, f: impl Fn(&mut Lighting)) {
    let Some(snapshot) = &s.snapshot else { return };
    let record = snapshot.profile(s.editing).lighting.clone();
    let debounce = snapshot.timing.debounce_ms;
    let mut lighting = record.lighting();
    f(&mut lighting);
    let directions = lighting.effect.directions();
    if lighting.direction.is_none_or(|d| !directions.contains(&d)) {
        lighting.direction = directions.first().copied();
    }
    let profile = s.editing;
    s.write_lighting(profile, record.with_lighting(&lighting, debounce));
}

fn rgb(c: Rgb) -> rune::Color {
    rune::Color::srgb_u8(c.r, c.g, c.b)
}

pub fn view(s: &State, p: Palette) -> El {
    let Some(snapshot) = &s.snapshot else {
        return col().key("lighting").child(crate::view::waiting(s, p));
    };
    let l = snapshot.profile(s.editing).lighting.lighting();
    col()
        .key("lighting")
        .w_full()
        .gap(16.0)
        .child(
            row()
                .key("toolbar")
                .w_full()
                .gap(12.0)
                .items_center()
                .child(crate::view::profile_picker(s, p))
                .child(row().key("spacer").grow(1.0))
                .child(
                    text("Each profile keeps its own lighting.")
                        .key("hint")
                        .font(SMALL)
                        .color(p.muted),
                ),
        )
        .child(preview(&l, p))
        .child(
            row()
                .key("panels")
                .w_full()
                .gap(16.0)
                .items_start()
                .child(effects(&l, p).grow(1.0))
                .child(controls(&l, p).w(420.0)),
        )
}

fn preview(l: &Lighting, p: Palette) -> El {
    let level = f32::from(l.brightness) / f32::from(MAX_LEVEL);
    row()
        .key("preview")
        .w_full()
        .h(28.0)
        .gap(4.0)
        .padding(6.0)
        .radius(12.0)
        .fill(p.panel)
        .border(1.0, p.line)
        .children((0..36).map(move |i| {
            let color = if l.brightness == 0 {
                p.cap
            } else if l.rainbow || !l.effect.takes_color() {
                rune::oklch(0.72, 0.17, i as f32 * 10.0)
            } else {
                rgb(l.color)
            };
            el().key(format!("led-{i}"))
                .grow(1.0)
                .h_full()
                .radius(3.0)
                .fill(color)
                .opacity(0.25 + 0.75 * level)
        }))
}

fn effects(l: &Lighting, p: Palette) -> El {
    widgets::card("effects", p)
        .child(widgets::overline("Effect", p))
        .child(
            row()
                .key("grid")
                .w_full()
                .gap(8.0)
                .flex_wrap()
                .children(Effect::ALL.into_iter().map(|effect| {
                    let on = l.effect == effect;
                    widgets::chip(
                        format!("effect-{}", effect.wire()),
                        effect.label(),
                        on,
                        p,
                        move |s: &mut State| change(s, |l| l.effect = effect),
                    )
                    .help(if effect.reacts_to_typing() {
                        "Lights up as you type"
                    } else {
                        effect.label()
                    })
                })),
        )
}

fn levels(key: &str, value: u8, names: [&str; 5], p: Palette, set: fn(&mut Lighting, u8)) -> El {
    row().key(format!("{key}-row")).child(widgets::segmented(
        key,
        (0..=MAX_LEVEL)
            .map(|level| {
                let f: Box<dyn Fn(&mut State)> = Box::new(move |s: &mut State| change(s, |l| set(l, level)));
                (names[usize::from(level)].to_owned(), value == level, f)
            })
            .collect(),
        p,
    ))
}

fn controls(l: &Lighting, p: Palette) -> El {
    let mut card = widgets::card("controls", p)
        .child(widgets::overline("Brightness", p))
        .child(levels(
            "brightness",
            l.brightness,
            ["Off", "1", "2", "3", "4"],
            p,
            |l, v| l.brightness = v,
        ))
        .child(widgets::overline("Speed", p))
        .child(levels("speed", l.speed, ["1", "2", "3", "4", "5"], p, |l, v| {
            l.speed = v
        }));
    let directions = l.effect.directions();
    if !directions.is_empty() {
        card = card.child(widgets::overline("Direction", p)).child(
            row()
                .key("directions")
                .gap(6.0)
                .flex_wrap()
                .children(directions.iter().map(|d| {
                    let d = *d;
                    widgets::chip(
                        format!("dir-{d:?}"),
                        d.label(),
                        l.direction == Some(d),
                        p,
                        move |s: &mut State| change(s, |l| l.direction = Some(d)),
                    )
                })),
        );
    }
    if l.effect.takes_color() {
        card = card
            .child(widgets::overline("Color", p))
            .child(
                row()
                    .key("rainbow-row")
                    .gap(10.0)
                    .items_center()
                    .child(widgets::toggle("rainbow", l.rainbow, p, |s: &mut State| {
                        change(s, |l| l.rainbow = !l.rainbow)
                    }))
                    .child(text("Rainbow").key("rainbow-label").font(BODY).color(p.text)),
            )
            .child(
                row()
                    .key("swatches")
                    .gap(8.0)
                    .flex_wrap()
                    .opacity(if l.rainbow { 0.35 } else { 1.0 })
                    .children(SWATCHES.into_iter().map(|(name, color)| {
                        let on = !l.rainbow && l.color == color;
                        el().key(format!("swatch-{name}"))
                            .role("button")
                            .label(name)
                            .checked(on)
                            .help(name)
                            .size(30.0, 30.0)
                            .radius(15.0)
                            .fill(rgb(color))
                            .border(if on { 3.0 } else { 1.0 }, if on { p.text } else { p.line })
                            .on_press(crate::view::widgets::press(move |s: &mut State| {
                                change(s, |l| {
                                    l.rainbow = false;
                                    l.color = color;
                                })
                            }))
                    })),
            );
    }
    card
}

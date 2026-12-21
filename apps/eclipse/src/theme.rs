use eclipse_protocol::Rgb;
use rune::{Color, Shadow, oklch};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub raised: Color,
    pub line: Color,
    pub rule: Color,
    pub cap_edge: Color,
    pub text: Color,
    pub soft: Color,
    pub muted: Color,
    pub faint: Color,
    pub ink: Color,
    pub accent: Color,
    pub warn: Color,
    pub bad: Color,
    pub scrim: Color,
    pub well: Color,
}

pub fn palette() -> Palette {
    Palette {
        bg: Color::srgb(0x000000),
        panel: Color::srgb(0x0e0e0e),
        raised: Color::srgb(0x161616),
        line: Color::srgb(0x2a2a2a),
        rule: Color::srgb(0x1c1c1c),
        cap_edge: Color::srgb(0x3a3a3a),
        text: Color::srgb(0xf6f6f3),
        soft: Color::srgb(0xd6d6d3),
        muted: Color::srgb(0x8c8c8c),
        faint: Color::srgb(0x5c5c5c),
        ink: Color::srgb(0x111111),
        accent: Color::srgb(0xfff8ee),
        warn: oklch(0.84, 0.13, 80.0),
        bad: oklch(0.72, 0.17, 25.0),
        scrim: Color::srgba(0x000000c7),
        well: Color::srgb(0x0a0a0a),
    }
}

pub fn rgb(c: Rgb) -> Color {
    Color::srgb_u8(c.r, c.g, c.b)
}

fn shadow(x: f32, y: f32, blur: f32, spread: f32, rgba: u32) -> Shadow {
    Shadow {
        x,
        y,
        blur,
        spread,
        color: Color::srgba(rgba),
        inset: false,
    }
}

fn inset(x: f32, y: f32, blur: f32, spread: f32, rgba: u32) -> Shadow {
    Shadow {
        inset: true,
        ..shadow(x, y, blur, spread, rgba)
    }
}

pub fn pill() -> [Shadow; 2] {
    [
        inset(0.0, 1.0, 0.0, 0.0, 0xffffff14),
        inset(0.0, 0.0, 0.0, 1.0, 0xffffff12),
    ]
}

pub struct Lit {
    pub stops: [(f32, Color); 3],
    pub shadows: [Shadow; 2],
}

pub fn lit_pill() -> Lit {
    Lit {
        stops: [
            (0.0, Color::srgb(0xffffff)),
            (0.45, Color::srgb(0xf6f6f3)),
            (1.0, Color::srgb(0xdadad6)),
        ],
        shadows: [
            inset(0.0, 1.0, 0.0, 0.0, 0xffffffe6),
            shadow(0.0, 0.0, 16.0, 1.0, 0xfff4e240),
        ],
    }
}

pub fn ring(rgba: u32) -> Shadow {
    inset(0.0, 0.0, 0.0, 1.0, rgba)
}

pub fn lit_dot() -> [Shadow; 2] {
    [
        shadow(0.0, 0.0, 0.0, 4.0, 0xfff8ee1f),
        shadow(0.0, 0.0, 10.0, 2.0, 0xfff4e266),
    ]
}

pub fn haze() -> [(f32, Color); 3] {
    [
        (0.0, Color::srgba(0xfff4e21f)),
        (0.35, Color::srgba(0xfff4e20a)),
        (0.7, Color::srgba(0xfff4e200)),
    ]
}

pub struct Field {
    pub fill: Color,
    pub shadows: Vec<Shadow>,
}

pub fn search_field(focused: bool) -> Field {
    if focused {
        Field {
            fill: Color::srgb(0x0e0e0e),
            shadows: vec![
                ring(0x8c8c8cff),
                shadow(0.0, 0.0, 0.0, 4.0, 0xffffff0d),
                shadow(0.0, 0.0, 18.0, 0.0, 0xfff4e214),
            ],
        }
    } else {
        Field {
            fill: Color::srgb(0x0a0a0a),
            shadows: vec![ring(0x2a2a2aff), inset(0.0, 1.0, 2.0, 0.0, 0x00000099)],
        }
    }
}

pub fn clear_button() -> Color {
    Color::srgba(0xffffff14)
}

pub fn control_ink() -> Color {
    Color::srgb(0xc8c8c4)
}

pub struct Case {
    pub fill: Color,
    pub stops: [(f32, Color); 3],
    pub shadows: [Shadow; 4],
}

pub fn case() -> Case {
    Case {
        fill: Color::srgb(0x0a0a0a),
        stops: [
            (0.0, Color::srgb(0x1e1e1e)),
            (0.4, Color::srgb(0x111111)),
            (1.0, Color::srgb(0x0a0a0a)),
        ],
        shadows: [
            inset(0.0, 1.0, 0.0, 0.0, 0xffffff47),
            ring(0xffffff0d),
            shadow(0.0, -12.0, 40.0, 0.0, 0xffffff0d),
            shadow(0.0, 30.0, 60.0, 0.0, 0x000000e6),
        ],
    }
}

pub struct CapLook {
    pub fill: Color,
    pub wall: [(f32, Color); 4],
    pub sides: [(f32, Color); 4],
    pub wall_shadows: [Shadow; 5],
    pub face: [Color; 2],
    pub sheen: Color,
    pub face_shadows: [Shadow; 4],
    pub legend: Color,
}

pub fn cap_look(light: bool) -> CapLook {
    if light {
        CapLook {
            fill: Color::srgb(0xb4b4b0),
            wall: [
                (0.0, Color::srgb(0xf4f4f1)),
                (0.3, Color::srgb(0xd2d2ce)),
                (0.7, Color::srgb(0xb4b4b0)),
                (1.0, Color::srgb(0xc6c6c2)),
            ],
            sides: [
                (0.0, Color::srgba(0x00000029)),
                (0.14, Color::srgba(0x00000000)),
                (0.86, Color::srgba(0x00000000)),
                (1.0, Color::srgba(0x00000038)),
            ],
            wall_shadows: [
                inset(0.0, 1.0, 0.0, 0.0, 0xffffffe6),
                inset(0.0, -1.0, 0.0, 0.0, 0xffffff59),
                shadow(0.0, 1.0, 1.0, 0.0, 0x00000099),
                shadow(0.0, 4.0, 4.0, 0.0, 0x00000073),
                shadow(0.0, 10.0, 18.0, 0.0, 0x00000066),
            ],
            face: [Color::srgb(0xdcdcd8), Color::srgb(0xf7f7f4)],
            sheen: Color::srgba(0xffffffe6),
            face_shadows: [
                inset(0.0, 2.0, 3.0, 0.0, 0x00000029),
                inset(0.0, -1.0, 0.0, 0.0, 0xfffffff2),
                shadow(0.0, -1.0, 0.0, 0.0, 0xffffffb3),
                shadow(0.0, 1.0, 1.0, 0.0, 0x0000001f),
            ],
            legend: Color::srgb(0x1a1a1a),
        }
    } else {
        CapLook {
            fill: Color::srgb(0x141414),
            wall: [
                (0.0, Color::srgb(0x3a3a3a)),
                (0.3, Color::srgb(0x222222)),
                (0.7, Color::srgb(0x141414)),
                (1.0, Color::srgb(0x1a1a1a)),
            ],
            sides: [
                (0.0, Color::srgba(0x00000073)),
                (0.14, Color::srgba(0x00000000)),
                (0.86, Color::srgba(0x00000000)),
                (1.0, Color::srgba(0x0000008c)),
            ],
            wall_shadows: [
                inset(0.0, 1.0, 0.0, 0.0, 0xffffff29),
                inset(0.0, -1.0, 0.0, 0.0, 0xffffff0d),
                shadow(0.0, 1.0, 1.0, 0.0, 0x000000e6),
                shadow(0.0, 4.0, 4.0, 0.0, 0x00000099),
                shadow(0.0, 10.0, 18.0, 0.0, 0x0000008c),
            ],
            face: [Color::srgb(0x1a1a1a), Color::srgb(0x2a2a2a)],
            sheen: Color::srgba(0xffffff0d),
            face_shadows: [
                inset(0.0, 2.0, 3.0, 0.0, 0x0000008c),
                inset(0.0, -1.0, 0.0, 0.0, 0xffffff12),
                shadow(0.0, -1.0, 0.0, 0.0, 0xffffff1a),
                shadow(0.0, 1.0, 1.0, 0.0, 0x00000059),
            ],
            legend: Color::srgb(0xe6e6e3),
        }
    }
}

pub fn selected_corona() -> [Shadow; 4] {
    [
        shadow(0.0, 0.0, 60.0, 16.0, 0xfff0dc40),
        shadow(0.0, 0.0, 18.0, 5.0, 0xfff4e299),
        shadow(0.0, 0.0, 0.0, 3.5, 0xfff8eeff),
        shadow(0.0, 0.0, 0.0, 2.0, 0x050505ff),
    ]
}

pub fn held_corona() -> [Shadow; 2] {
    [
        shadow(0.0, 0.0, 0.0, 1.0, 0xfff8ee8c),
        shadow(0.0, 0.0, 18.0, 3.0, 0xfff4e240),
    ]
}

pub struct Sheet {
    pub stops: [(f32, Color); 2],
    pub shadows: Vec<Shadow>,
}

pub fn drawer() -> Sheet {
    Sheet {
        stops: [(0.0, Color::srgb(0x111111)), (1.0, Color::srgb(0x0a0a0a))],
        shadows: vec![
            inset(1.0, 0.0, 0.0, 0.0, 0xffffff17),
            shadow(-30.0, 0.0, 60.0, 0.0, 0x000000cc),
        ],
    }
}

pub fn handle() -> Sheet {
    Sheet {
        stops: [(0.0, Color::srgb(0x161616)), (1.0, Color::srgb(0x0c0c0c))],
        shadows: vec![
            inset(1.0, 0.0, 0.0, 0.0, 0xffffff1f),
            inset(0.0, 1.0, 0.0, 0.0, 0xffffff14),
            inset(0.0, -1.0, 0.0, 0.0, 0xffffff0a),
            shadow(-10.0, 0.0, 30.0, 0.0, 0x000000ff),
        ],
    }
}

pub struct Menu {
    pub stops: [(f32, Color); 3],
    pub shadows: [Shadow; 4],
    pub row: Color,
    pub button: Color,
    pub button_ring: Shadow,
    pub idle: Color,
}

pub fn menu() -> Menu {
    Menu {
        stops: [
            (0.0, Color::srgb(0x1a1a1a)),
            (0.45, Color::srgb(0x0e0e0e)),
            (1.0, Color::srgb(0x090909)),
        ],
        shadows: [
            inset(0.0, 1.0, 0.0, 0.0, 0xffffff2e),
            ring(0xffffff0f),
            shadow(0.0, 30.0, 60.0, 0.0, 0x000000f2),
            shadow(0.0, 0.0, 80.0, 0.0, 0xfff4e20d),
        ],
        row: Color::srgba(0xffffff0a),
        button: Color::srgba(0xffffff0f),
        button_ring: ring(0xffffff1a),
        idle: Color::srgb(0xb4b4b1),
    }
}

pub fn dialog() -> Case {
    Case {
        fill: Color::srgb(0x0e0e0e),
        stops: [
            (0.0, Color::srgb(0x1a1a1a)),
            (0.4, Color::srgb(0x0e0e0e)),
            (1.0, Color::srgb(0x090909)),
        ],
        shadows: [
            inset(0.0, 1.0, 0.0, 0.0, 0xffffff2e),
            ring(0xffffff0f),
            shadow(0.0, 40.0, 80.0, 0.0, 0x000000ff),
            shadow(0.0, -10.0, 80.0, 0.0, 0xfff4e20f),
        ],
    }
}

pub fn glow(blur: f32, rgba: u32) -> Shadow {
    shadow(0.0, 0.0, blur, 0.0, rgba)
}

pub fn led(c: Rgb) -> Color {
    rgb(c).mix(Color::WHITE, 0.1)
}

pub fn spectrum(t: f32) -> Color {
    oklch(0.8, 0.16, 25.0 + 330.0 * t)
}

pub fn rainbow() -> [(f32, Color); 8] {
    [
        (0.0, Color::srgb(0xff0000)),
        (0.1429, Color::srgb(0xffbe00)),
        (0.2857, Color::srgb(0x00ff28)),
        (0.4286, Color::srgb(0x00dcff)),
        (0.5714, Color::srgb(0x003cff)),
        (0.7143, Color::srgb(0x9600ff)),
        (0.8571, Color::srgb(0xff008c)),
        (1.0, Color::srgb(0xff0000)),
    ]
}

pub struct Lamp {
    pub shadows: [Shadow; 7],
    pub legend: Color,
    pub legend_glow: [(f32, Color); 2],
}

pub fn lamp(c: Color, strength: f32) -> Lamp {
    let a = |alpha: f32| c.alpha((alpha * strength).min(1.0));
    let glow = |x: f32, y: f32, blur: f32, spread: f32, alpha: f32, inset: bool| Shadow {
        x,
        y,
        blur,
        spread,
        color: a(alpha),
        inset,
    };
    Lamp {
        shadows: [
            glow(0.0, 5.0, 18.0, -6.0, 0.5, false),
            glow(0.0, 6.0, 10.0, -4.0, 0.75, false),
            glow(0.0, 3.0, 3.0, -1.0, 0.9, false),
            glow(0.0, 1.5, 0.0, -0.5, 1.0, false),
            glow(-1.0, -3.0, 2.0, -1.0, 0.3, true),
            glow(1.0, -3.0, 2.0, -1.0, 0.3, true),
            glow(0.0, -6.0, 6.0, -5.0, 0.6, true),
        ],
        legend: Color::srgb(0xe6e6e3).mix(c, strength.min(1.0)),
        legend_glow: [(5.0, a(0.65)), (1.0, a(0.9))],
    }
}

pub fn swatch_ring(c: Color) -> [Shadow; 3] {
    [
        Shadow {
            color: c.alpha(0.6),
            ..shadow(0.0, 0.0, 14.0, 3.0, 0)
        },
        shadow(0.0, 0.0, 0.0, 3.5, 0xfff8eeff),
        shadow(0.0, 0.0, 0.0, 2.0, 0x050505ff),
    ]
}

pub struct Eclipse {
    pub haze: [(f32, Color); 3],
    pub sun: Color,
    pub corona: [Shadow; 3],
    pub moon: [(f32, Color); 3],
    pub limb: Shadow,
}

pub fn eclipse() -> Eclipse {
    Eclipse {
        haze: [
            (0.0, Color::srgba(0xfff4e42e)),
            (0.533, Color::srgba(0xfff4e40f)),
            (1.0, Color::srgba(0xfff4e400)),
        ],
        sun: Color::srgb(0xfff8ee),
        corona: [
            shadow(0.0, 0.0, 7.0, 1.0, 0xfffaf2f2),
            shadow(0.0, 0.0, 30.0, 7.0, 0xfff4e2a6),
            shadow(0.0, 0.0, 90.0, 21.0, 0xfff0dc40),
        ],
        moon: [
            (0.0, Color::srgb(0x0b0a09)),
            (0.5, Color::srgb(0x040404)),
            (1.0, Color::srgb(0x000000)),
        ],
        limb: inset(6.0, -4.0, 12.0, 0.0, 0xffecd21f),
    }
}

pub fn star(alpha: f32) -> Color {
    Color::srgb(0xffffff).alpha(alpha)
}

pub fn umbra() -> [(f32, Color); 4] {
    [
        (0.0, Color::srgba(0x0000001a)),
        (0.38, Color::srgba(0x0000008c)),
        (0.72, Color::srgba(0x000000e0)),
        (1.0, Color::srgb(0x000000)),
    ]
}

pub fn searching_dot() -> Shadow {
    shadow(0.0, 0.0, 0.0, 4.0, 0x8c8c8c29)
}

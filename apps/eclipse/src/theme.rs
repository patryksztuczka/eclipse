use eclipse_protocol::Rgb;
use rune::{Color, oklch, oklcha};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub raised: Color,
    pub line: Color,
    pub cap: Color,
    pub cap_hover: Color,
    pub cap_edge: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub accent_text: Color,
    pub good: Color,
    pub warn: Color,
    pub bad: Color,
    pub glow: Color,
    pub scrim: Color,
}

pub fn palette() -> Palette {
    Palette {
        bg: oklch(0.165, 0.012, 285.0),
        panel: oklch(0.205, 0.014, 285.0),
        raised: oklch(0.245, 0.016, 285.0),
        line: oklch(0.305, 0.016, 285.0),
        cap: oklch(0.265, 0.012, 285.0),
        cap_hover: oklch(0.31, 0.016, 285.0),
        cap_edge: oklch(0.36, 0.014, 285.0),
        text: oklch(0.95, 0.008, 285.0),
        muted: oklch(0.72, 0.014, 285.0),
        faint: oklch(0.52, 0.014, 285.0),
        accent: oklch(0.72, 0.16, 305.0),
        accent_soft: oklcha(0.72, 0.16, 305.0, 0.18),
        accent_text: oklch(0.86, 0.09, 305.0),
        good: oklch(0.78, 0.15, 155.0),
        warn: oklch(0.82, 0.14, 80.0),
        bad: oklch(0.7, 0.18, 25.0),
        glow: oklch(0.82, 0.15, 80.0),
        scrim: oklcha(0.08, 0.01, 285.0, 0.62),
    }
}

pub fn rgb(c: Rgb) -> Color {
    Color::srgb_u8(c.r, c.g, c.b)
}

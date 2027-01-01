//! Palettes exactly as specified in ux/UX-ONTWERP.md §3.1/§3.2.

use csvcoder_core::HighlightColor;
use egui::{Color32, CornerRadius, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub panel2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_fill: Color32,
    pub zebra: Color32,
    pub row_base: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub ok: Color32,
}

const fn hex(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const DARK: Palette = Palette {
    bg: hex(0x15, 0x17, 0x1C),
    panel: hex(0x1C, 0x1F, 0x26),
    panel2: hex(0x22, 0x26, 0x2F),
    border: hex(0x2B, 0x30, 0x3B),
    text: hex(0xE6, 0xE9, 0xEF),
    muted: hex(0x9A, 0xA3, 0xB2),
    faint: hex(0x6B, 0x72, 0x80),
    accent: hex(0x5B, 0x9D, 0xFF),
    accent_fill: hex(0x2E, 0x4A, 0x7A),
    zebra: hex(0x1A, 0x1D, 0x24),
    row_base: hex(0x17, 0x1A, 0x20),
    hover: hex(0x26, 0x2B, 0x36),
    selected: hex(0x2A, 0x35, 0x50),
    warn: hex(0xE0, 0xA3, 0x3E),
    danger: hex(0xE5, 0x53, 0x4B),
    ok: hex(0x3F, 0xB2, 0x7F),
};

pub const LIGHT: Palette = Palette {
    bg: hex(0xF5, 0xF6, 0xF8),
    panel: hex(0xFF, 0xFF, 0xFF),
    panel2: hex(0xEE, 0xF0, 0xF4),
    border: hex(0xDD, 0xE1, 0xE8),
    text: hex(0x1B, 0x1F, 0x27),
    muted: hex(0x5C, 0x65, 0x75),
    faint: hex(0x8A, 0x93, 0xA3),
    accent: hex(0x2F, 0x6F, 0xDE),
    accent_fill: hex(0xDC, 0xE9, 0xFD),
    zebra: hex(0xF7, 0xF8, 0xFA),
    row_base: hex(0xFF, 0xFF, 0xFF),
    hover: hex(0xED, 0xF2, 0xFB),
    selected: hex(0xDC, 0xE9, 0xFD),
    warn: hex(0xB7, 0x79, 0x1F),
    danger: hex(0xC9, 0x3A, 0x32),
    ok: hex(0x1E, 0x7E, 0x4F),
};

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK
    } else {
        LIGHT
    }
}

/// (fill, text) for a highlight in the current mode.
pub fn highlight_colors(color: HighlightColor, dark: bool) -> (Color32, Color32) {
    match (color, dark) {
        (HighlightColor::Red, true) => (hex(0x6E, 0x2B, 0x30), hex(0xFF, 0xD9, 0xDB)),
        (HighlightColor::Orange, true) => (hex(0x6E, 0x4A, 0x1F), hex(0xFF, 0xE3, 0xB8)),
        (HighlightColor::Yellow, true) => (hex(0x6B, 0x5E, 0x1A), hex(0xFF, 0xF0, 0xB3)),
        (HighlightColor::Green, true) => (hex(0x23, 0x5C, 0x3A), hex(0xCF, 0xF5, 0xDA)),
        (HighlightColor::Red, false) => (hex(0xFB, 0xD5, 0xD5), hex(0x7A, 0x1F, 0x1F)),
        (HighlightColor::Orange, false) => (hex(0xFD, 0xE3, 0xC2), hex(0x7A, 0x4A, 0x12)),
        (HighlightColor::Yellow, false) => (hex(0xFF, 0xF0, 0xB3), hex(0x6B, 0x5A, 0x00)),
        (HighlightColor::Green, false) => (hex(0xCD, 0xEE, 0xD6), hex(0x14, 0x53, 0x2D)),
    }
}

/// Saturated dot colour for the palette buttons / menus.
pub fn highlight_dot(color: HighlightColor) -> Color32 {
    match color {
        HighlightColor::Red => hex(0xE5, 0x53, 0x4B),
        HighlightColor::Orange => hex(0xE8, 0x93, 0x0C),
        HighlightColor::Yellow => hex(0xD9, 0xA4, 0x00),
        HighlightColor::Green => hex(0x2F, 0xA8, 0x4F),
    }
}

pub fn visuals(dark: bool) -> Visuals {
    let p = palette(dark);
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.panel2;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.danger;
    v.selection.bg_fill = p.accent_fill;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(6);
    v.menu_corner_radius = CornerRadius::same(6);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = CornerRadius::same(6);
    w.inactive.bg_fill = p.panel2;
    w.inactive.weak_bg_fill = p.panel2;
    w.inactive.bg_stroke = Stroke::new(1.0, p.border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = CornerRadius::same(6);
    w.hovered.bg_fill = p.hover;
    w.hovered.weak_bg_fill = p.hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = CornerRadius::same(6);
    w.active.bg_fill = p.accent_fill;
    w.active.weak_bg_fill = p.accent_fill;
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = CornerRadius::same(6);
    w.open.bg_fill = p.panel2;
    w.open.weak_bg_fill = p.panel2;
    w.open.bg_stroke = Stroke::new(1.0, p.border);
    w.open.fg_stroke = Stroke::new(1.0, p.text);
    w.open.corner_radius = CornerRadius::same(6);
    v
}

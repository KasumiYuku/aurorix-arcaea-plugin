use aurorix_render::{CanvasKit, Color, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::theme;

pub(crate) mod deco;
mod head;
mod note;

pub const ID: &str = "doodle";

pub const SIZE: (i32, i32) = (2600, 3048);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const INK: Color = Color::rgb(0x2C, 0x2C, 0x2C);

pub const INK_SOFT: Color = Color::new(0x2C, 0x2C, 0x2C, 0x8E);

pub const INK_FAINT: Color = Color::new(0x2C, 0x2C, 0x2C, 0x3A);

pub const RULED: Color = Color::new(0x2C, 0x2C, 0x2C, 0x12);

pub const CREAM: Color = Color::rgb(0xFF, 0xFE, 0xF5);

pub const RED: Color = Color::rgb(0xFF, 0x6B, 0x6B);

pub const TEAL: Color = Color::rgb(0x4E, 0xCD, 0xC4);

pub const YELLOW: Color = Color::rgb(0xFF, 0xD9, 0x3D);

pub const OLIVE: Color = Color::rgb(0xA9, 0x8D, 0x16);

pub const PAPER_EDGE: Color = Color::new(0xF2, 0xEE, 0xDD, 0xFF);

pub const TAPE: Color = Color::new(0xFF, 0xD9, 0x3D, 0xD2);

pub const TAPE_TEAL: Color = Color::new(0x4E, 0xCD, 0xC4, 0xD2);

pub const DASH_W: f32 = 3.0;

pub const MARGIN: f32 = 76.0;

pub const COLS: usize = 5;

pub const CARD_W: f32 = 468.0;

pub const CARD_GAP_X: f32 = 27.0;

pub const TOP_Y: f32 = 660.0;

pub const TOP_H: f32 = 204.0;

pub const TOP_GAP: f32 = 22.0;

pub const TOP_ROWS: usize = 2;

pub const REST_Y: f32 = 1112.0;

pub const REST_H: f32 = 204.0;

pub const REST_GAP: f32 = 22.0;

pub const REST_ROWS: usize = 8;

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    paper(kit);
    head::paint(kit, input);
    note::paint_all(kit, input);
    head::footer(kit, input);
}

pub(crate) fn clear_ink(skin: &crate::cards::theme::B50Theme, clear: Option<i32>) -> Color {
    let tick = &skin.colors.tick;
    match clear {
        Some(3) | Some(6) => tick.pm.0,
        Some(2) => tick.fr.0,
        Some(5) => tick.hc.0,
        Some(4) => tick.ec.0,
        Some(1) => tick.nc.0,
        Some(0) => tick.tl.0,
        _ => tick.unknown.0,
    }
}

pub(crate) fn clear_deep(skin: &crate::cards::theme::B50Theme, clear: Option<i32>) -> Color {
    let ink = &skin.colors.score_ink;
    match clear {
        Some(3) | Some(6) => ink.pm.0,
        Some(2) => ink.fr.0,
        Some(5) => ink.hc.0,
        Some(4) => ink.ec.0,
        Some(1) => ink.nc.0,
        Some(0) => ink.tl.0,
        _ => ink.unknown.0,
    }
}

pub(crate) fn clear_tag(clear: Option<i32>) -> &'static str {
    match clear {
        Some(3) | Some(6) => "PM",
        Some(2) => "FR",
        Some(5) => "HC",
        Some(4) => "EC",
        Some(1) => "NC",
        Some(0) => "TL",
        _ => "—",
    }
}

pub(crate) fn display_style(size: f32, ink: Color) -> TextStyle {
    theme::style(theme::family(theme::FONT_DISPLAY).as_str(), size.round().max(1.0) as u32, ink)
}

pub(crate) fn body_style(size: f32, ink: Color) -> TextStyle {
    theme::style(theme::family(theme::FONT_TEXT).as_str(), size.round().max(1.0) as u32, ink)
}

pub(crate) fn number_style(size: f32, ink: Color) -> TextStyle {
    theme::style(theme::family(theme::FONT_DISPLAY).as_str(), size.round().max(1.0) as u32, ink)
}

fn paper(kit: &CanvasKit<'_>) {
    kit.fill_rect(deco::area(0.0, 0.0, W, H), CREAM);
    deco::ruled(kit, W, H - 120.0, 72.0, RULED);
    deco::holes(kit, 28.0, &[520.0, H / 2.0, H - 520.0], 12.0);
}


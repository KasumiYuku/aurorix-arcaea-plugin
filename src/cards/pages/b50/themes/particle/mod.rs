use aurorix_render::skia_safe::{BlendMode, Paint, PaintStyle, Point, Rect};
use aurorix_render::{
    CanvasKit, Color, Gradient, GradientStop, LinearGradient, RadialGradient, TextStyle,
};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

mod cards;
mod foot;
mod head;

pub const ID: &str = "particle";

pub const SCALE: f32 = 2.1667;

pub const SIZE: (i32, i32) = (2600, 2560);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 96.0;

pub const GAP: f32 = 28.0;

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const GRID_TOP: f32 = 660.0;

pub const CARD_H: f32 = 152.0;

pub const PITCH: f32 = CARD_H + GAP;

pub const CARD_W: f32 = (W - M * 2.0 - GAP * (COLS as f32 - 1.0)) / COLS as f32;

pub const GRID_BOTTOM: f32 = GRID_TOP + PITCH * ROWS as f32 - GAP;

pub const FOOT_BASELINE: f32 = GRID_BOTTOM + 78.0;

pub const RADIUS: f32 = 26.0;

pub const RADIUS_SMALL: f32 = 18.0;

pub const BG: Color = Color::rgb(0x0A, 0x0E, 0x1A);

pub const INK: Color = Color::rgb(0x0F, 0x14, 0x19);

pub const MIST: Color = Color::rgb(0xE0, 0xE8, 0xFF);

pub const BLUE: Color = Color::rgb(0x64, 0xC8, 0xFF);

pub const TEAL: Color = Color::rgb(0x64, 0xFF, 0xC8);

pub const VIOLET: Color = Color::rgb(0xA7, 0x8B, 0xFA);

pub const GLASS: Color = Color::new(0xE0, 0xE8, 0xFF, 0x0F);

pub const GLASS_RAISED: Color = Color::new(0xE0, 0xE8, 0xFF, 0x1A);

pub const EDGE: Color = Color::new(0xE0, 0xE8, 0xFF, 0x1F);

pub const MUTED: Color = Color::new(0xE0, 0xE8, 0xFF, 0xB3);

pub const DIM: Color = Color::new(0xE0, 0xE8, 0xFF, 0x70);

pub const FAINT: Color = Color::new(0xE0, 0xE8, 0xFF, 0x4D);

const CELLS: usize = 10;

const LINK: f32 = 300.0;

const GLOW_SIGMA: f32 = 13.0;

const HAZE: u8 = 0x1A;

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), BG);
    nebula(kit);
    field(kit);
    head::paint(kit, input);
    cards::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn fill_round(kit: &CanvasKit<'_>, rect: Rect, radius: f32, ink: Color) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(ink.to_skia());
    kit.canvas()
        .draw_round_rect(rect, radius, radius, &paint);
}

pub fn glow(kit: &CanvasKit<'_>, rect: Rect, radius: f32, ink: Color, sigma: f32) {
    let pad = sigma * 3.0;
    let spread = area(
        rect.left() - pad,
        rect.top() - pad,
        rect.width() + pad * 2.0,
        rect.height() + pad * 2.0,
    );
    kit.layer(
        spread,
        f32::from(ink.a) / 255.0,
        BlendMode::SrcOver,
        |outer| {
            outer.blur_layer_in(spread, sigma, |inner| {
                fill_round(inner, rect, radius, Color::new(ink.r, ink.g, ink.b, 0xFF));
            });
        },
    );
}

pub fn edge_round(
    kit: &CanvasKit<'_>,
    rect: Rect,
    radius: f32,
    top: Color,
    bottom: Color,
    width: f32,
) {
    let inset = Rect::from_ltrb(
        rect.left() + width / 2.0,
        rect.top() + width / 2.0,
        rect.right() - width / 2.0,
        rect.bottom() - width / 2.0,
    );
    let gradient = Gradient::Linear(LinearGradient::vertical([
        GradientStop::new(0.0, top),
        GradientStop::new(1.0, bottom),
    ]));
    let Ok(shader) = gradient.shader(inset) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width);
    paint.set_shader(shader);
    kit.canvas().draw_round_rect(inset, radius, radius, &paint);
}

pub fn panel(kit: &CanvasKit<'_>, rect: Rect, radius: f32, raised: bool) {
    let halo = match raised {
        true => Color::new(BLUE.r, BLUE.g, BLUE.b, 0x2C),
        false => Color::new(BLUE.r, BLUE.g, BLUE.b, HAZE),
    };
    glow(kit, rect, radius, halo, GLOW_SIGMA);
    fill_round(kit, rect, radius, INK.with_alpha(0xDD));
    let (top, bottom) = match raised {
        true => (GLASS_RAISED, GLASS),
        false => (GLASS, Color::new(0xE0, 0xE8, 0xFF, 0x07)),
    };
    sketch::fill_round_gradient(kit, rect, radius, top, bottom);
    let (edge_top, edge_bottom) = match raised {
        true => (
            Color::new(0xE0, 0xE8, 0xFF, 0x50),
            Color::new(0xE0, 0xE8, 0xFF, 0x1C),
        ),
        false => (
            Color::new(0xE0, 0xE8, 0xFF, 0x42),
            Color::new(0xE0, 0xE8, 0xFF, 0x14),
        ),
    };
    edge_round(kit, rect, radius, edge_top, edge_bottom, 1.5);
}

pub fn dot(kit: &CanvasKit<'_>, cx: f32, cy: f32, radius: f32, ink: Color) {
    let halo = area(cx - radius * 3.0, cy - radius * 3.0, radius * 6.0, radius * 6.0);
    fill_round(
        kit,
        halo,
        radius * 3.0,
        Color::new(ink.r, ink.g, ink.b, (f32::from(ink.a) * 0.08) as u8),
    );
    let core = area(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
    fill_round(kit, core, radius, ink);
}

fn nebula(kit: &CanvasKit<'_>) {
    let cores = [
        (0.74, 0.26, 1500.0, VIOLET, 0x12),
        (0.34, 0.88, 1700.0, BLUE, 0x0D),
    ];
    for (fx, fy, radius, ink, alpha) in cores {
        let cx = W * fx;
        let cy = H * fy;
        let rect = area(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
        let gradient = Gradient::Radial(
            RadialGradient::new([
                GradientStop::new(0.0, ink.with_alpha(alpha)),
                GradientStop::new(0.42, ink.with_alpha((f32::from(alpha) * 0.4) as u8)),
                GradientStop::new(1.0, ink.with_alpha(0)),
            ])
            .with_center(Point::new(cx, cy)),
        );
        let Ok(shader) = gradient.shader(rect) else {
            continue;
        };
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_shader(shader);
        kit.canvas().draw_rect(rect, &paint);
    }
}

fn field(kit: &CanvasKit<'_>) {
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) as f32) / ((1u64 << 31) as f32)
    };
    let cell_w = W / CELLS as f32;
    let cell_h = H / CELLS as f32;
    let mut points = Vec::with_capacity(CELLS * CELLS);
    for cell in 0..CELLS * CELLS {
        if cell % 25 == 3 {
            continue;
        }
        let x = (cell % CELLS) as f32 * cell_w + next() * cell_w;
        let y = (cell / CELLS) as f32 * cell_h + next() * cell_h;
        let radius = 2.0 + next() * 3.4;
        let ink = match (next() * 3.0) as usize {
            0 => BLUE,
            1 => VIOLET,
            _ => TEAL,
        };
        let ink = ink.with_alpha(fade_at(x, y));
        points.push((x, y, radius, ink));
    }
    for (index, (x, y, _, _)) in points.iter().enumerate() {
        for (ox, oy, _, _) in points.iter().skip(index + 1) {
            let dx = x - ox;
            let dy = y - oy;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > LINK {
                continue;
            }
            let fade = 1.0 - distance / LINK;
            let alpha = (fade * fade * 0x3C as f32).round() as u8;
            if alpha < 4 {
                continue;
            }
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_stroke_width(1.5);
            paint.set_color(Color::new(BLUE.r, BLUE.g, BLUE.b, alpha).to_skia());
            kit.canvas().draw_line((*x, *y), (*ox, *oy), &paint);
        }
    }
    for (x, y, radius, ink) in points {
        dot(kit, x, y, radius, ink);
    }
}

fn fade_at(x: f32, y: f32) -> u8 {
    if (M..1600.0).contains(&x) && (60.0..650.0).contains(&y) {
        return 0x5A;
    }
    if y > GRID_TOP - 40.0 {
        return 0x86;
    }
    0xFF
}

pub fn display(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_DISPLAY, size, ink)
}

pub fn body(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_TEXT, size, ink)
}

fn sized(family: &str, size: f32, ink: Color) -> TextStyle {
    theme::style(
        theme::family(family).as_str(),
        (size * SCALE).round().max(1.0) as u32,
        ink,
    )
}

pub fn label(kit: &CanvasKit<'_>, value: &str, x: f32, baseline: f32, ink: Color) {
    let upper = value.to_uppercase();
    sketch::text_spaced(kit, &body(12.0, ink), upper.as_str(), x, baseline, ink, 3.0);
}

pub fn clear_tag(clear: Option<i32>) -> &'static str {
    match clear {
        Some(3) | Some(6) => "PM",
        Some(2) => "FR",
        Some(5) => "HC",
        Some(4) => "EC",
        Some(1) => "NC",
        Some(0) => "TL",
        _ => "--",
    }
}

pub fn tag_ink(clear: Option<i32>) -> Color {
    match clear {
        Some(3) | Some(6) => TEAL,
        Some(2) => BLUE,
        Some(5) => MIST,
        Some(0) => Color::new(0xFF, 0x7A, 0x9C, 0xFF),
        _ => DIM,
    }
}

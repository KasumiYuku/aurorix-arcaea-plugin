use aurorix_render::skia_safe::{Paint, PaintStyle, PathBuilder, Point, Rect};
use aurorix_render::{CanvasKit, Color, Gradient, GradientStop, RadialGradient, TextStyle};

use crate::cards::pages::b50::{score_tier, B50Input, ScoreTier};
use crate::cards::sketch;
use crate::cards::theme;

mod cards;
mod foot;
mod head;

pub const ID: &str = "graffiti";

pub const SCALE: f32 = 2.1667;

pub const SIZE: (i32, i32) = (2600, 2600);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 64.0;

pub const EDGE: f32 = 9.0;

pub const OFFSET: f32 = 13.0;

pub const ASPHALT: Color = Color::rgb(0x1C, 0x1C, 0x1E);

pub const BAND: Color = Color::rgb(0x11, 0x11, 0x13);

pub const PANEL: Color = Color::rgb(0x24, 0x24, 0x27);

pub const ROSE: Color = Color::rgb(0xFF, 0x2D, 0x55);

pub const CYAN: Color = Color::rgb(0x00, 0xE5, 0xFF);

pub const YELLOW: Color = Color::rgb(0xFF, 0xEA, 0x00);

pub const VIOLET: Color = Color::rgb(0xB6, 0x20, 0xE0);

pub const ORANGE: Color = Color::rgb(0xFF, 0x6D, 0x00);

pub const INK: Color = Color::rgb(0x12, 0x12, 0x14);

pub const TEXT: Color = Color::rgb(0xF4, 0xF4, 0xF5);

pub const MUTED: Color = Color::rgb(0xA1, 0xA1, 0xAA);

pub const RUST: Color = Color::rgb(0xBE, 0x3A, 0x55);

pub const SPRAYS: [Color; 5] = [ROSE, CYAN, YELLOW, VIOLET, ORANGE];

pub const COLS: usize = 5;
pub const ROWS: usize = 10;

pub const GAP: f32 = 34.0;

pub const CARD_H: f32 = 150.0;

pub const PITCH: f32 = CARD_H + GAP;

pub const CARD_W: f32 = (W - M * 2.0 - GAP * (COLS as f32 - 1.0)) / COLS as f32;

pub const GRID_TOP: f32 = 620.0;

pub const GRID_BOTTOM: f32 = GRID_TOP + PITCH * ROWS as f32 - GAP;

pub const FOOT_BASELINE: f32 = GRID_BOTTOM + 82.0;

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), ASPHALT);
    band(kit);
    bricks(kit);
    blobs(kit);
    head::paint(kit, input);
    cards::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn frame(kit: &CanvasKit<'_>, rect: Rect, ink: Color, thick: f32) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(thick);
    paint.set_color(ink.to_skia());
    kit.canvas().draw_rect(rect, &paint);
}

pub fn hard(kit: &CanvasKit<'_>, rect: Rect, ink: Color) {
    kit.fill_rect(
        area(rect.left() + OFFSET, rect.top() + OFFSET, rect.width(), rect.height()),
        ink,
    );
}

pub fn tag(kit: &CanvasKit<'_>, rect: Rect, edge: Color, shade: Color, fill: Color) {
    hard(kit, rect, shade);
    kit.fill_rect(rect, fill);
    frame(kit, rect, edge, EDGE);
}

pub fn turned(kit: &CanvasKit<'_>, degrees: f32, pivot: Point, draw: impl FnOnce()) {
    let canvas = kit.canvas();
    canvas.save();
    canvas.rotate(degrees, Some(pivot));
    draw();
    canvas.restore();
}

pub fn skewed(kit: &CanvasKit<'_>, degrees: f32, pivot: Point, draw: impl FnOnce()) {
    let canvas = kit.canvas();
    let shear = -degrees.to_radians().tan();
    canvas.save();
    canvas.translate((pivot.x, pivot.y));
    canvas.skew((shear, 0.0));
    canvas.translate((-pivot.x, -pivot.y));
    draw();
    canvas.restore();
}

pub fn tilt(index: usize) -> f32 {
    const ANGLES: [f32; 6] = [-3.0, 2.2, -1.4, 3.0, -2.4, 1.2];
    ANGLES[(index * 7 + 3) % ANGLES.len()]
}

pub fn card_tilt(index: usize) -> f32 {
    const ANGLES: [f32; 4] = [-1.2, 0.9, -0.6, 1.2];
    ANGLES[(index * 5 + 1) % ANGLES.len()]
}

pub fn spray(index: usize) -> Color {
    SPRAYS[index % SPRAYS.len()]
}

pub fn shade(index: usize) -> Color {
    SPRAYS[(index + 1) % SPRAYS.len()]
}

pub fn clear_ink(clear_type: Option<i32>, score: i64) -> Color {
    match clear_type {
        Some(3) | Some(6) => YELLOW,
        Some(2) => VIOLET,
        Some(5) => ROSE,
        Some(4) => CYAN,
        Some(1) => ORANGE,
        Some(0) => RUST,
        _ => match score_tier(score) {
            ScoreTier::Pm => YELLOW,
            ScoreTier::Nc => ORANGE,
            ScoreTier::Unknown => MUTED,
        },
    }
}

fn band(kit: &CanvasKit<'_>) {
    kit.fill_rect(area(0.0, 0.0, W, GRID_TOP - 24.0), BAND);
}

fn bricks(kit: &CanvasKit<'_>) {
    const BRICK_W: f32 = 145.0;
    const BRICK_H: f32 = 54.0;
    const JOINT: f32 = 9.0;
    const COURSE: f32 = BRICK_H + JOINT;
    const RUN: f32 = BRICK_W + JOINT;
    let joint = Color::new(0x00, 0x00, 0x00, 0x55);
    let mut y = 0.0;
    while y < H {
        kit.fill_rect(area(0.0, y, W, JOINT), joint);
        y += COURSE;
    }
    let mut row = 0usize;
    let mut top = JOINT;
    while top < H {
        let shift = match row % 2 {
            0 => 0.0,
            _ => RUN * 0.5,
        };
        let mut x = shift - RUN;
        while x < W {
            kit.fill_rect(area(x, top, JOINT, BRICK_H.min(H - top)), joint);
            x += RUN;
        }
        top += COURSE;
        row += 1;
    }
}

fn blobs(kit: &CanvasKit<'_>) {
    let spots = [
        (0.06, 0.05, 190.0, ROSE),
        (0.95, 0.11, 150.0, CYAN),
        (0.79, 0.55, 210.0, VIOLET),
        (0.10, 0.72, 170.0, ORANGE),
        (0.97, 0.93, 140.0, YELLOW),
    ];
    for (fx, fy, radius, ink) in spots {
        let cx = W * fx;
        let cy = H * fy;
        let rect = area(cx - radius, cy - radius, radius * 2.0, radius * 2.0);
        let gradient = Gradient::Radial(
            RadialGradient::new([
                GradientStop::new(0.0, ink.with_alpha(0x99)),
                GradientStop::new(0.62, ink.with_alpha(0x47)),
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

pub fn spray_text(
    kit: &CanvasKit<'_>,
    size: f32,
    ink: Color,
    text: &str,
    x: f32,
    baseline: f32,
) {
    const RINGS: [(f32, usize, u8); 2] = [(0.10, 8, 0x16), (0.045, 6, 0x32)];
    for (reach, steps, alpha) in RINGS {
        let halo = ink.with_alpha(alpha);
        let style = display(size, halo);
        let radius = size * reach;
        for step in 0..steps {
            let angle = std::f32::consts::TAU * step as f32 / steps as f32;
            sketch::text(
                kit,
                &style,
                text,
                x + angle.cos() * radius,
                baseline + angle.sin() * radius,
                halo,
            );
        }
    }
    sketch::text(kit, &display(size, ink), text, x, baseline, ink);
}

pub fn drip(kit: &CanvasKit<'_>, x: f32, top: f32, width: f32, height: f32, ink: Color, alpha: u8) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(ink.with_alpha(alpha).to_skia());
    let center = x + width * 0.5;
    let stem = (width * 0.5).max(3.0);
    let bulb = width * 0.5;
    let neck = (height - bulb * 1.7).max(6.0);
    let mut builder = PathBuilder::new();
    builder.move_to((center - stem * 0.5, top));
    builder.line_to((center + stem * 0.5, top));
    builder.line_to((center + bulb, top + neck));
    builder.line_to((center - bulb, top + neck));
    builder.close();
    kit.canvas().draw_path(&builder.detach(), &paint);
    kit.canvas()
        .draw_circle(Point::new(center, top + neck + bulb * 0.6), bulb, &paint);
}

pub fn drips(kit: &CanvasKit<'_>, right: f32, top: f32, edge: Color, ground: Color) {
    drip(kit, right - 112.0, top, 17.0, 52.0, edge, 0xE6);
    drip(kit, right - 76.0, top, 12.0, 30.0, ground, 0xC8);
    drip(kit, right - 44.0, top, 17.0, 40.0, edge, 0xB8);
}

pub fn label(kit: &CanvasKit<'_>, value: &str, x: f32, baseline: f32, ink: Color) {
    let upper = value.to_uppercase();
    sketch::text_spaced(kit, &body(14.0, ink), upper.as_str(), x, baseline, ink, 1.6);
}

pub fn underline(kit: &CanvasKit<'_>, x: f32, width: f32, baseline: f32, ink: Color, degrees: f32) {
    turned(kit, degrees, Point::new(x, baseline), || {
        kit.fill_rect(area(x, baseline, width * 1.04, 8.0), ink);
    });
}

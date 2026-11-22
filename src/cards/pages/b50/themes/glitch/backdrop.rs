use aurorix_render::skia_safe::{Paint, Point, Rect};
use aurorix_render::{CanvasKit, Color, Gradient, GradientStop, LinearGradient, RadialGradient};

use super::{area, H, W};

const TOP: (u8, u8, u8) = (0x06, 0x06, 0x0A);

const BOTTOM: (u8, u8, u8) = (0x1A, 0x1A, 0x26);

pub(crate) fn paint(kit: &CanvasKit<'_>) {
    vertical(kit, area(0.0, 0.0, W, H));
    bloom(kit, 1180.0, 250.0, 1700.0, 700.0, Color::new(0x00, 0xE5, 0xD8, 0x1C));
    kit.fill_rect(area(0.0, 92.0, W, 1.0), Color::new(0x00, 0xE5, 0xD8, 0x46));
}

fn vertical(kit: &CanvasKit<'_>, rect: Rect) {
    let stops = vec![
        GradientStop::new(0.0, rgb(TOP)),
        GradientStop::new(0.55, rgb(TOP)),
        GradientStop::new(1.0, rgb(BOTTOM)),
    ];
    let gradient = Gradient::Linear(LinearGradient::vertical(stops));
    let Ok(shader) = gradient.shader(rect) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    kit.canvas().draw_rect(rect, &paint);
}

fn bloom(kit: &CanvasKit<'_>, cx: f32, cy: f32, rx: f32, ry: f32, ink: Color) {
    let steps = 24u32;
    let mut stops = Vec::with_capacity(steps as usize + 1);
    for index in 0..=steps {
        let t = index as f32 / steps as f32;
        let fall = (1.0 - t) * (1.0 - t);
        let alpha = (f32::from(ink.a) * fall).round() as u8;
        stops.push(GradientStop::new(t, Color::new(ink.r, ink.g, ink.b, alpha)));
    }
    let gradient = Gradient::Radial(RadialGradient::new(stops).with_center(Point::new(0.0, 0.0)));
    let unit = Rect::from_xywh(-1.0, -1.0, 2.0, 2.0);
    let Ok(shader) = gradient.shader(unit) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    let canvas = kit.canvas();
    canvas.save();
    canvas.translate(Point::new(cx, cy));
    canvas.scale((rx, ry));
    canvas.draw_rect(unit, &paint);
    canvas.restore();
}

fn rgb(channels: (u8, u8, u8)) -> Color {
    Color::new(channels.0, channels.1, channels.2, 0xFF)
}

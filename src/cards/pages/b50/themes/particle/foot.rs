use aurorix_render::skia_safe::Paint;
use aurorix_render::{CanvasKit, Gradient, GradientStop, LinearGradient};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;

use super::{area, body, DIM, FAINT, FOOT_BASELINE, M, W};

const RULE_GAP: f32 = 48.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let texts = input.theme.b50().texts.clone();
    let stamp = match input.generated_at.as_deref() {
        Some(stamp) => format!("{}{stamp}", texts.footer_left),
        None => texts.footer_left.clone(),
    };
    rule(kit, M, W - M, FOOT_BASELINE - RULE_GAP);
    let face = body(12.0, DIM);
    sketch::text(kit, &face, stamp.as_str(), M, FOOT_BASELINE, DIM);
    let credit = match input.cn {
        true => texts.footer_right_cn.clone(),
        false => texts.footer_right_intl.clone(),
    };
    sketch::text_right(kit, &face, credit.as_str(), W - M, FOOT_BASELINE, DIM);
}

fn rule(kit: &CanvasKit<'_>, left: f32, right: f32, baseline: f32) {
    let rect = area(left, baseline, right - left, 1.0);
    let gradient = Gradient::Linear(LinearGradient::horizontal([
        GradientStop::new(0.0, FAINT.with_alpha(0x00)),
        GradientStop::new(0.25, FAINT),
        GradientStop::new(0.75, FAINT),
        GradientStop::new(1.0, FAINT.with_alpha(0x00)),
    ]));
    let Ok(shader) = gradient.shader(rect) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    kit.canvas().draw_rect(rect, &paint);
}

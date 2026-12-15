use aurorix_render::CanvasKit;

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;

use super::{area, body, FOOT_BASELINE, FOOT_TOP, H, INK, M, PAPER, W};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let texts = input.theme.b50().texts.clone();
    kit.fill_rect(area(-40.0, FOOT_TOP, W + 80.0, H - FOOT_TOP), INK);
    let stamp = match input.generated_at.as_deref() {
        Some(stamp) => format!("{}{stamp}", texts.footer_left),
        None => texts.footer_left.clone(),
    };
    let face = body(18.0, PAPER);
    sketch::text(kit, &face, stamp.to_uppercase().as_str(), M, FOOT_BASELINE, PAPER);
    let credit = match input.cn {
        true => texts.footer_right_cn.clone(),
        false => texts.footer_right_intl.clone(),
    };
    sketch::text_right(
        kit,
        &face,
        credit.to_uppercase().as_str(),
        W - M,
        FOOT_BASELINE,
        PAPER,
    );
}

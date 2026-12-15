use aurorix_render::CanvasKit;

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;

use super::{body, FOOT_BASELINE, M, MUTED, W};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let texts = input.theme.b50().texts.clone();
    let stamp = match input.generated_at.as_deref() {
        Some(stamp) => format!("{}{stamp}", texts.footer_left),
        None => texts.footer_left.clone(),
    };
    sketch::text(kit, &body(14.0, MUTED), stamp.as_str(), M, FOOT_BASELINE, MUTED);
    let credit = match input.cn {
        true => texts.footer_right_cn.clone(),
        false => texts.footer_right_intl.clone(),
    };
    sketch::text_right(kit, &body(14.0, MUTED), credit.as_str(), W - M, FOOT_BASELINE, MUTED);
}

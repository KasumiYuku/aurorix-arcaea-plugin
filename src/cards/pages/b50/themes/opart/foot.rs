use aurorix_render::CanvasKit;

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;

use super::{body, label, label_width, BLACK, FOOT_BASELINE, M, W};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    label(kit, "CREATED", M, FOOT_BASELINE);
    if let Some(stamp) = input
        .generated_at
        .as_deref()
        .filter(|stamp| !stamp.is_empty())
    {
        sketch::text(
            kit,
            &body(24.0, BLACK),
            stamp,
            M + label_width(kit, "CREATED") + 24.0,
            FOOT_BASELINE,
            BLACK,
        );
    }
    let credit = match input.cn {
        true => input.theme.b50().texts.footer_right_cn.clone(),
        false => input.theme.b50().texts.footer_right_intl.clone(),
    };
    sketch::text_right(
        kit,
        &body(24.0, BLACK),
        credit.as_str(),
        W - M,
        FOOT_BASELINE,
        BLACK,
    );
}

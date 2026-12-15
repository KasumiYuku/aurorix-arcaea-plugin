use aurorix_render::CanvasKit;

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;

use super::{
    mono, rule, text, DIM, FAINT, FOOT_BASELINE, FOOT_RULE, M, W,
};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    rule(kit, M, W - M, FOOT_RULE, super::LINE);
    sketch::text(
        kit,
        &mono(22.0, DIM),
        "EOF // STREAM CLOSED",
        M,
        FOOT_BASELINE,
        DIM,
    );
    let meta = format!("CREATED {}", input.generated_at.as_deref().unwrap_or("--"));
    sketch::text_center(
        kit,
        &text(18.0, FAINT),
        meta.as_str(),
        W / 2.0,
        FOOT_BASELINE,
        FAINT,
    );
    let credit = match input.cn {
        true => input.theme.b50().texts.footer_right_cn.to_uppercase(),
        false => input.theme.b50().texts.footer_right_intl.to_uppercase(),
    };
    sketch::text_right(
        kit,
        &text(20.0, DIM),
        credit.as_str(),
        W - M,
        FOOT_BASELINE,
        DIM,
    );
}

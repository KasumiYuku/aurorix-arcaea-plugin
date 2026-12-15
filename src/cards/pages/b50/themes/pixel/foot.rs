use aurorix_render::CanvasKit;

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::pages::b50::card;

use super::{
    area, bevel, mono, rule, slot, text, FOOT_BASELINE, FOOT_H, FOOT_RULE, FOOT_TOP, M,
    MUTED, W,
};

const SLOTS: usize = 9;

const SLOT_SIZE: f32 = 56.0;

const SLOT_GAP: f32 = 6.0;

const ITEM: f32 = 26.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    rule(kit, M, W - M, FOOT_RULE, super::LO);
    let rows = input.board_rows();
    let total = SLOTS as f32 * SLOT_SIZE + (SLOTS as f32 - 1.0) * SLOT_GAP;
    let left = (W - total) / 2.0;
    for index in 0..SLOTS {
        let cell = area(
            left + index as f32 * (SLOT_SIZE + SLOT_GAP),
            FOOT_TOP,
            SLOT_SIZE,
            FOOT_H,
        );
        slot(kit, cell);
        let Some(row) = rows.get(index) else {
            continue;
        };
        let item = area(
            cell.left() + (SLOT_SIZE - ITEM) / 2.0,
            cell.top() + (FOOT_H - ITEM) / 2.0,
            ITEM,
            ITEM,
        );
        bevel(kit, item, card::chip_colors(row.difficulty).1);
    }
    let texts = input.theme.b50().texts.clone();
    let stamp = match input.generated_at.as_deref() {
        Some(stamp) => format!("{}{stamp}", texts.footer_left),
        None => texts.footer_left.clone(),
    };
    sketch::text(kit, &mono(20.0, MUTED), stamp.as_str(), M, FOOT_BASELINE, MUTED);
    let credit = match input.cn {
        true => texts.footer_right_cn.clone(),
        false => texts.footer_right_intl.clone(),
    };
    sketch::text_right(
        kit,
        &text(22.0, MUTED),
        credit.as_str(),
        W - M,
        FOOT_BASELINE,
        MUTED,
    );
}

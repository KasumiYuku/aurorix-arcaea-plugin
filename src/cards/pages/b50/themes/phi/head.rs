use aurorix_render::skia_safe::Rect;
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::{header_stats, B50Input};
use crate::cards::{avatar, sketch};
use crate::domain::BoardKind;
use crate::model::Difficulty;

use super::{
    area, body, display, fill_skew, line, paste_skew, pill_rect, rank_badge, three_decimals,
    skew_shift, width_of, Side, CALIB_WIDTH, MARGIN, NOTE_INK, NICKNAME_BASELINE, NICKNAME_MAX,
    NICKNAME_RIGHT, NICKNAME_SIZE, PANEL_INK, PANEL_TOP, PILL_INK, PILL_PAD, PILL_SIZE,
    PILL_TEXT_INK, PILL_TOP, PLATE_NOTE_BASELINE, PLATE_NOTE_SIZE, PLATE_TITLE_BASELINE,
    PLATE_TITLE_SIZE, RANK_ACCENT, RANK_BADGE_TOP, SCORE_INK, SKEW, STATS_BAR_H, STATS_COLS,
    PLATE_STAT_DECIMALS, STATS_GAP, STATS_LIFT, STATS_PAD, STATS_SIZE,
};

const FALLBACK_AVATAR: &str = "char_icons/光_hikari_0_icon.png";

const AVATAR_SOLID: aurorix_render::Color = aurorix_render::Color::new(0x64, 0x58, 0x7E, 0xFF);

const AVATAR_EDGE: aurorix_render::Color = aurorix_render::Color::new(0xFF, 0xFF, 0xFF, 0x8C);

const AVATAR_EDGE_W: f32 = 2.0;

const AVATAR_ZOOM: f32 = 1.46;

const PTT_DIGIT_RATIO: f32 = 2.0;

const PTT_INSET: f32 = 2.0;

const PTT_LIFT: f32 = 0.07;

const PTT_MID: f32 = 0.36;

const LABELS: [Difficulty; 4] = [
    Difficulty::Future,
    Difficulty::Eternal,
    Difficulty::Beyond,
    Difficulty::Ins,
];

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let dy = super::player_bar_dy().round();
    plate(kit, input);
    stats(kit, input);
    player(kit, input, dy);
}

fn plate(kit: &CanvasKit<'_>, input: &B50Input) {
    let title = input
        .theme
        .b50()
        .kicker(input.board.map(BoardKind::as_str))
        .to_string();
    sketch::text(
        kit,
        &display(PLATE_TITLE_SIZE, SCORE_INK),
        title.as_str(),
        MARGIN,
        PLATE_TITLE_BASELINE,
        SCORE_INK,
    );
    let note = match input.note.is_empty() {
        true => board_note(input),
        false => input.note.clone(),
    };
    if note.is_empty() {
        return;
    }
    sketch::text(
        kit,
        &body(PLATE_NOTE_SIZE, NOTE_INK),
        note.as_str(),
        MARGIN,
        PLATE_NOTE_BASELINE,
        NOTE_INK,
    );
}

fn board_note(input: &B50Input) -> String {
    let rows = input.board_rows();
    let parts: Vec<String> = header_stats(input, &rows, PLATE_STAT_DECIMALS)
        .into_iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect();
    parts.join(" · ")
}

fn player(kit: &CanvasKit<'_>, input: &B50Input, dy: f32) {
    let name = nickname(kit, input.badge.name.as_str());
    let name_width = name.as_ref().map(|(_, width)| *width).unwrap_or(0.0);
    let panel = shift(super::panel_rect(name_width), dy);
    fill_skew(kit, panel, SKEW, PANEL_INK);
    if let Some((value, _)) = name.as_ref() {
        sketch::text_right(
            kit,
            &body(NICKNAME_SIZE, SCORE_INK),
            value.as_str(),
            NICKNAME_RIGHT,
            NICKNAME_BASELINE + dy,
            SCORE_INK,
        );
    }
    let badge = shift(rank_badge(), dy);
    rank_frame(kit, badge, input);
    let avatar_win = shift(super::avatar_window(), dy);
    let pill = shift(pill_rect(), dy);
    fill_skew(kit, pill, SKEW, PILL_INK);
    let label = match input.ptt.or(input.badge.ptt).filter(|value| *value > 0.0) {
        Some(ptt) => three_decimals(ptt),
        None => String::from("--"),
    };
    let visible = area(
        pill.left(),
        pill.top(),
        (CALIB_WIDTH - pill.left()).max(1.0),
        pill.height(),
    );
    if let Some((center, baseline, size)) =
        pill_layout(kit, label.as_str(), visible, avatar_win, PILL_PAD)
    {
        sketch::text_center(
            kit,
            &body(size, PILL_TEXT_INK),
            label.as_str(),
            center,
            baseline,
            PILL_TEXT_INK,
        );
    }
    let key = input.badge.avatar.clone().unwrap_or_else(|| {
        match kit.asset(FALLBACK_AVATAR).is_ok() {
            true => String::from(FALLBACK_AVATAR),
            false => String::new(),
        }
    });
    if !paste_skew(kit, key.as_str(), avatar_win, SKEW, AVATAR_ZOOM) {
        sketch::fill_slant(
            kit,
            avatar_win,
            SKEW * avatar_win.height() / 2.0,
            AVATAR_SOLID,
        );
    }
    super::stroke_skew(kit, avatar_win, SKEW, AVATAR_EDGE_W, AVATAR_EDGE);
}

fn shift(rect: Rect, dy: f32) -> Rect {
    area(
        rect.left().round(),
        rect.top().round() + dy,
        rect.width(),
        rect.height(),
    )
}

fn nickname(kit: &CanvasKit<'_>, raw: &str) -> Option<(String, f32)> {
    let name = raw.trim();
    if name.is_empty() {
        return None;
    }
    let style = body(NICKNAME_SIZE, SCORE_INK);
    let trimmed = sketch::ellipsize(kit, &style, name, NICKNAME_MAX);
    if trimmed.is_empty() {
        return None;
    }
    let width = width_of(kit, &style, trimmed.as_str()).round();
    Some((trimmed, width))
}

fn rank_frame(kit: &CanvasKit<'_>, badge: Rect, input: &B50Input) {
    let frame = avatar::resolved_frame(input.ptt.or(input.badge.ptt), input.badge.frame);
    let key = match frame {
        Some(index) => format!("avatar/rating/rating_{index}.png"),
        None => String::from("avatar/rating/rating_off.png"),
    };
    let Some(crop) = sketch::rating_crop(key.as_str()) else {
        return;
    };
    let aspect = crop.width() / crop.height().max(1.0);
    let center = badge.top() + (PANEL_TOP + PILL_TOP) / 2.0 - RANK_BADGE_TOP;
    let height = (PILL_TOP - PANEL_TOP - PTT_INSET).max(1.0);
    let width = (height * aspect).max(1.0);
    let plate = area(
        badge.center_x() - width / 2.0,
        center - height / 2.0,
        width,
        height,
    );
    if !sketch::paste_crop_clip(kit, key.as_str(), crop, plate) {
        return;
    }
    let Some(value) = input.ptt.or(input.badge.ptt).filter(|value| *value > 0.0) else {
        return;
    };
    let label = format!("{}", value.trunc() as i64);
    let size = (width / PTT_DIGIT_RATIO).round().max(1.0);
    let cx = plate.center_x();
    let baseline = plate.center_y() - height * PTT_LIFT + size * PTT_MID;
    for (dx, dy) in [(-1.0_f32, 0.0_f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        sketch::text_center(
            kit,
            &display(size, PILL_TEXT_INK),
            label.as_str(),
            cx + dx,
            baseline + dy,
            PILL_TEXT_INK,
        );
    }
    sketch::text_center(
        kit,
        &display(size, SCORE_INK),
        label.as_str(),
        cx,
        baseline,
        SCORE_INK,
    );
}

fn pill_layout(
    kit: &CanvasKit<'_>,
    label: &str,
    plate: Rect,
    avatar: Rect,
    pad: f32,
) -> Option<(f32, f32, f32)> {
    let y = (plate.top() + plate.bottom()) / 2.0;
    let mut left = plate.left() + skew_shift(plate.top(), plate.bottom(), y);
    let right = plate.right() + skew_shift(plate.top(), plate.bottom(), y);
    let visible = avatar.right() + skew_shift(avatar.top(), avatar.bottom(), y);
    if visible > left {
        left = visible;
    }
    let avail = right - left - 2.0 * pad;
    if avail <= 0.0 {
        return None;
    }
    let mut size = PILL_SIZE;
    let style = body(size, PILL_TEXT_INK);
    let width = width_of(kit, &style, label);
    if width > avail {
        size *= avail / width.max(1.0);
    }
    let lift = size * STATS_LIFT / STATS_SIZE;
    Some(((left + right) / 2.0, y + lift, size))
}

fn stats(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    if rows.is_empty() {
        return;
    }
    let band = super::stats_band();
    let baseline = super::stats_baseline().trunc();
    let bar_h = STATS_BAR_H.round();
    let bar_y = (band.top() + band.height() / 2.0 - STATS_BAR_H / 2.0).round();
    for (index, difficulty) in LABELS.iter().enumerate().take(STATS_COLS - 1) {
        let slot = super::stats_slot(index);
        if slot.width() <= 0.0 {
            continue;
        }
        let Some((played, total)) = input.library_band(*difficulty) else {
            continue;
        };
        let label = difficulty.as_str();
        let value = format!("{played}/{total}");
        line(
            kit,
            &body(STATS_SIZE, NOTE_INK),
            label,
            slot.left() + STATS_PAD,
            baseline,
            Side::Left,
            NOTE_INK,
        );
        line(
            kit,
            &display(STATS_SIZE, SCORE_INK),
            value.as_str(),
            slot.right() - STATS_PAD,
            baseline,
            Side::Right,
            SCORE_INK,
        );
        let label_width = width_of(kit, &body(STATS_SIZE, NOTE_INK), label);
        let value_width = width_of(kit, &body(STATS_SIZE, NOTE_INK), value.as_str());
        let x0 = slot.left() + STATS_PAD + label_width + STATS_GAP;
        let x1 = slot.right() - STATS_PAD - value_width - STATS_GAP;
        if x1 - x0 < STATS_BAR_H {
            continue;
        }
        let track = Rect::from_ltrb(x0.round(), bar_y, x1.round(), bar_y + bar_h);
        fill_skew(kit, track, SKEW, PANEL_INK);
        let filled = (track.width() * played as f32 / total.max(1) as f32).round();
        if filled > 0.0 {
            let filled = filled.min(track.width());
            fill_skew(
                kit,
                Rect::from_ltrb(track.left(), track.top(), track.left() + filled, track.bottom()),
                SKEW,
                RANK_ACCENT,
            );
        }
    }
    total_slot(kit, input, baseline);
}

fn total_slot(kit: &CanvasKit<'_>, input: &B50Input, baseline: f32) {
    let slot = super::stats_slot(STATS_COLS - 1);
    if slot.width() <= 0.0 {
        return;
    }
    let (label, value) = match (input.board_stat.clone(), input.library_total()) {
        (Some((label, value)), _) => (label, value),
        (None, Some((played, total))) => (String::from("已记录"), format!("{played}/{total}")),
        (None, None) => return,
    };
    let label_width = width_of(kit, &body(STATS_SIZE, NOTE_INK), label.as_str());
    let value_width = width_of(kit, &body(STATS_SIZE, NOTE_INK), value.as_str());
    let value_x = slot.right() - STATS_PAD;
    let label_x = value_x - value_width - label_width - STATS_GAP;
    if label_x >= slot.left() + STATS_PAD {
        line(
            kit,
            &body(STATS_SIZE, NOTE_INK),
            label.as_str(),
            label_x,
            baseline,
            Side::Left,
            NOTE_INK,
        );
    }
    line(
        kit,
        &display(STATS_SIZE, SCORE_INK),
        value.as_str(),
        value_x,
        baseline,
        Side::Right,
        SCORE_INK,
    );
}

use aurorix_render::skia_safe::Point;
use aurorix_render::CanvasKit;

use crate::cards::avatar;
use crate::cards::pages::b50::{header_stats, B50Input, STAT_DECIMALS};
use crate::cards::sketch;

use crate::domain::BoardKind;

use super::deco;
use super::{body_style, clear_ink, display_style, number_style};
use super::{
    DASH_W, INK, INK_FAINT, INK_SOFT, MARGIN, OLIVE, PAPER_EDGE, RED, TAPE, TEAL, YELLOW,
};

const TITLE: (f32, f32, f32, f32) = (MARGIN, 92.0, 720.0, 500.0);

const PHOTO: (f32, f32, f32, f32) = (836.0, 92.0, 470.0, 500.0);

const PLAYER: (f32, f32, f32, f32) = (1346.0, 92.0, 1178.0, 238.0);

const STATS: (f32, f32, f32, f32) = (1346.0, 348.0, 1178.0, 244.0);

const CLEARS: [(i32, &str); 6] = [
    (3, "PURE MEMORY"),
    (2, "FULL RECALL"),
    (5, "HARD CLEAR"),
    (4, "EASY CLEAR"),
    (1, "NORMAL CLEAR"),
    (0, "TRACK LOST"),
];

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    title_strip(kit, input);
    polaroid(kit, input);
    player_note(kit, input);
    stats_note(kit, input);
}

fn center(box_: (f32, f32, f32, f32)) -> Point {
    Point::new(box_.0 + box_.2 / 2.0, box_.1 + box_.3 / 2.0)
}

fn title_strip(kit: &CanvasKit<'_>, input: &B50Input) {
    let (x, y, width, height) = TITLE;
    let pivot = center(TITLE);
    let kicker = input
        .theme
        .b50()
        .kicker(input.board.map(BoardKind::as_str))
        .to_string();
    deco::rotated(kit, pivot.x, pivot.y, -3.0, || {
        deco::note_panel(kit, deco::area(x, y, width, height), YELLOW, 12.0, DASH_W, INK);
        sketch::text(
            kit,
            &body_style(28.0, INK_SOFT),
            "PLAYER NOTEBOOK",
            x + 54.0,
            y + 130.0,
            INK_SOFT,
        );
        let avail = width - 108.0;
        let mut size = 108.0_f32;
        let measured = sketch::text_width(kit, &display_style(size, INK), &kicker);
        if measured > avail {
            size *= avail / measured;
        }
        let baseline = y + 234.0;
        let drawn = sketch::text(
            kit,
            &display_style(size, INK),
            &kicker,
            x + 54.0,
            baseline,
            INK,
        );
        deco::squiggle(kit, x + 54.0, x + 54.0 + drawn, baseline + 18.0, 4.5, 4.0, RED);
        deco::dashed_line(
            kit,
            x + 54.0,
            y + 298.0,
            x + width - 54.0,
            y + 298.0,
            2.0,
            INK_FAINT,
        );
        for (index, (clear, name)) in CLEARS.iter().enumerate() {
            let cx = x + 70.0 + (index % 2) as f32 * 366.0;
            let cy = y + 352.0 + (index / 2) as f32 * 58.0;
            kit.circle(Point::new(cx, cy), 13.0, clear_ink(input.theme.b50(), Some(*clear)));
            deco::dashed_circle(kit, cx, cy, 15.0, 2.0, INK);
            sketch::text(kit, &body_style(28.0, INK), name, cx + 32.0, cy + 9.0, INK);
        }
        let label = "ARCAEA";
        let label_style = display_style(28.0, OLIVE);
        let label_width = sketch::text_width(kit, &label_style, label) + 44.0;
        let sticker = deco::area(
            x + width - 54.0 - label_width,
            y + 44.0,
            label_width,
            46.0,
        );
        deco::rotated(kit, sticker.center_x(), sticker.center_y(), -1.4, || {
            kit.fill_rect(sticker, YELLOW.with_alpha(0xC6));
            sketch::text_center(
                kit,
                &label_style,
                label,
                sticker.center_x(),
                sticker.center_y() + 10.0,
                OLIVE,
            );
        });
    });
    deco::tape(kit, x + 140.0, y + 6.0, 176.0, 40.0, TAPE);
    deco::pin(kit, x + width - 44.0, y + 24.0, 16.0, RED);
}

fn polaroid(kit: &CanvasKit<'_>, input: &B50Input) {
    let (x, y, width, height) = PHOTO;
    let pivot = center(PHOTO);
    deco::rotated(kit, pivot.x, pivot.y, 2.0, || {
        deco::note_panel(kit, deco::area(x, y, width, height), TEAL, 11.0, DASH_W, INK);
        let art = deco::area(x + 20.0, y + 20.0, width - 40.0, height - 40.0);
        match input.badge.character.as_deref().filter(|key| !key.is_empty()) {
            Some(key) => sketch::paste_cover_round(kit, key, art, 2.0, PAPER_EDGE),
            None => match input.badge.banner.as_deref().filter(|key| !key.is_empty()) {
                Some(key) => sketch::paste_cover_round(kit, key, art, 2.0, PAPER_EDGE),
                None => sketch::fill_round(kit, art, 2.0, PAPER_EDGE),
            },
        }
        deco::dashed_rect(kit, art, 2.5, INK);
    });
    deco::tape(kit, x + width / 2.0, y + 6.0, 164.0, 40.0, TAPE);
}

fn player_note(kit: &CanvasKit<'_>, input: &B50Input) {
    let (x, y, width, height) = PLAYER;
    let pivot = center(PLAYER);
    let ptt = input.ptt.or(input.badge.ptt);
    deco::rotated(kit, pivot.x, pivot.y, -1.2, || {
        deco::note_panel(kit, deco::area(x, y, width, height), RED, 12.0, DASH_W, INK);
        let radius = 68.0;
        let acx = x + 46.0 + radius;
        let acy = y + height / 2.0;
        deco::dashed_circle(kit, acx, acy, radius + 12.0, 3.0, INK);
        let half = crate::cards::avatar::frame_half_width(radius);
        let plate_left = acx - half / 2.0;
        let plate_h = radius * 1.25;
        let plate = deco::area(
            plate_left,
            acy - plate_h / 2.0,
            radius * 9.2,
            plate_h,
        );
        let (ink, _glow) = crate::cards::player::banner_plate(
            kit,
            plate,
            input.badge.banner.as_deref(),
            true,
        );
        let name_style = display_style(plate_h * 0.56, ink);
        let name_left = acx + half * 1.1;
        let name = sketch::ellipsize(
            kit,
            &name_style,
            &input.badge.name,
            plate.right() - name_left - 20.0,
        );
        sketch::text_center(
            kit,
            &name_style,
            &name,
            (name_left + plate.right()) / 2.0,
            plate.center_y() + plate_h * 0.2,
            ink,
        );
        let avatar = avatar::Avatar::new(input.badge.avatar.as_deref())
            .with_ptt(ptt)
            .with_frame(input.rank_frame.or(input.badge.frame))
            .with_global_rank(input.badge.global_rank);
        avatar::draw(kit, acx, acy, radius, &avatar);
        let right = x + width - 44.0;
        sketch::text_right(
            kit,
            &body_style(26.0, INK_SOFT),
            "BOT RANK",
            right,
            y + 106.0,
            INK_SOFT,
        );
        let rank_text = match input.bot_rank {
            Some(rank) => format!("#{rank}"),
            None => String::from("—"),
        };
        let total_text = match input.bot_rank.and(input.bot_total) {
            Some(total) if total > 0 => Some(format!("/{total}")),
            _ => None,
        };
        let avail = (right - plate.right() - 16.0).max(180.0);
        let base = 52.0_f32;
        let total_size = 26.0_f32;
        let measure = |rank_size: f32| -> (f32, f32) {
            let rank_width =
                sketch::text_width(kit, &display_style(rank_size, INK), rank_text.as_str());
            let total_width = match total_text.as_deref() {
                Some(text) => {
                    sketch::text_width(kit, &body_style(total_size, INK_SOFT), text) + 10.0
                }
                None => 0.0,
            };
            (rank_width, total_width)
        };
        let (mut rank_width, total_width) = measure(base);
        let mut rank_size = base;
        if rank_width + total_width > avail {
            rank_size = (base * avail / (rank_width + total_width)).max(18.0);
            rank_width = measure(rank_size).0;
        }
        let baseline = y + 172.0;
        let start = right - (rank_width + total_width);
        sketch::text(
            kit,
            &display_style(rank_size, INK),
            rank_text.as_str(),
            start,
            baseline,
            INK,
        );
        if let Some(text) = total_text.as_deref() {
            sketch::text(
                kit,
                &body_style(total_size, INK_SOFT),
                text,
                start + rank_width + 10.0,
                baseline,
                INK_SOFT,
            );
        }
    });
}

fn stats_note(kit: &CanvasKit<'_>, input: &B50Input) {
    let (x, y, width, height) = STATS;
    let pivot = center(STATS);
    let board_rows = input.board_rows();
    let rows = header_stats(input, &board_rows, STAT_DECIMALS);
    deco::rotated(kit, pivot.x, pivot.y, -0.9, || {
        deco::note_panel(kit, deco::area(x, y, width, height), TEAL, 12.0, DASH_W, INK);
        let step = 62.0;
        let base = y + 76.0;
        for (index, (label, value)) in rows.iter().take(3).enumerate() {
            let baseline = base + index as f32 * step;
            sketch::text(
                kit,
                &body_style(30.0, INK_SOFT),
                label,
                x + 44.0,
                baseline,
                INK_SOFT,
            );
            sketch::text_right(
                kit,
                &number_style(38.0, INK),
                value,
                x + width - 44.0,
                baseline,
                INK,
            );
            if index + 1 < rows.len().min(3) {
                deco::dashed_line(
                    kit,
                    x + 44.0,
                    baseline + 20.0,
                    x + width - 44.0,
                    baseline + 20.0,
                    2.0,
                    INK_FAINT,
                );
            }
        }
    });
}


pub(crate) fn footer(kit: &CanvasKit<'_>, input: &B50Input) {
    let texts = &input.theme.b50().texts;
    let face = body_style(30.0, INK_SOFT);
    let baseline = super::H - 58.0;
    if let Some(stamp) = input.generated_at.as_deref().filter(|value| !value.is_empty()) {
        let line = format!("{}{stamp}", texts.footer_left);
        let width = sketch::text_width(kit, &face, &line) + 40.0;
        let box_ = deco::area(MARGIN - 18.0, baseline - 32.0, width, 48.0);
        deco::rotated(kit, box_.center_x(), box_.center_y(), -1.2, || {
            kit.fill_rect(
                deco::area(box_.left() + 5.0, box_.top() + 5.0, box_.width(), box_.height()),
                YELLOW.with_alpha(0x8C),
            );
            kit.fill_rect(box_, super::CREAM);
            deco::dashed_rect(kit, box_, 2.5, INK_FAINT);
            sketch::text(kit, &face, &line, MARGIN, baseline, INK_SOFT);
        });
    }
    let credit = match input.cn {
        true => texts.footer_right_cn.clone(),
        false => texts.footer_right_intl.clone(),
    };
    let right = super::W - MARGIN;
    let width = sketch::text_right(kit, &face, &credit, right, baseline, INK_SOFT);
    deco::squiggle(
        kit,
        right - width,
        right,
        baseline + 16.0,
        3.0,
        2.5,
        RED.with_alpha(0xB4),
    );
}

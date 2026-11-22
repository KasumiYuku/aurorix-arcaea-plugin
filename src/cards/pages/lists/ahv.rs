use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};
use crate::cards::widgets::PlayerBadge;
use crate::model::{Grade, diff_display_weight};

pub const AHV_WIDTH: i32 = 1600;

const AHV_K: f32 = 1600.0 / 1532.0;

pub(super) const AHV_LEFT: f32 = 50.0 * K * AHV_K;

const AHV_RAIL_W: f32 = 154.0 * K * AHV_K;

const AHV_RAIL_GAP: f32 = 25.0 * K * AHV_K;

pub(super) const AHV_CARD_W: f32 = 188.0 * K * AHV_K;

const AHV_GAP_X: f32 = 25.0 * K * AHV_K;

const AHV_GAP_Y: f32 = 22.0 * K * AHV_K;

pub(super) const AHV_COLS: usize = 6;

pub(super) const AHV_COVER_H: f32 = AHV_CARD_W;

pub(super) const AHV_CARD_H: f32 = 242.0 * K * AHV_K;

const AHV_PITCH_X: f32 = AHV_CARD_W + AHV_GAP_X;

const AHV_PITCH_Y: f32 = AHV_CARD_H + AHV_GAP_Y;

pub(super) const AHV_COL_X0: f32 = AHV_LEFT + AHV_RAIL_W + AHV_RAIL_GAP;

pub(super) const AHV_RIGHT: f32 =
    AHV_COL_X0 + AHV_COLS as f32 * AHV_CARD_W + (AHV_COLS as f32 - 1.0) * AHV_GAP_X;

const AHV_SHADOW: f32 = 5.0 * K * AHV_K;

const AHV_LINE: f32 = 2.0 * K * AHV_K;

pub(super) const AHV_INFO_PAD: f32 = 8.0 * K * AHV_K;

pub(super) const AHV_ROW1_H: f32 = 28.0 * K * AHV_K;

pub(super) const AHV_ROW2_TOP: f32 = AHV_COVER_H + AHV_ROW1_H;

pub(super) const AHV_ROW2_H: f32 = 26.0 * K * AHV_K;

const AHV_TITLE_SIZE: f32 = 16.0 * K * AHV_K;

const AHV_TITLE_BASE: f32 = 208.0 * K * AHV_K;

const AHV_TITLE_MAX: f32 = 116.0 * K * AHV_K;

const AHV_PILL_W: f32 = 54.0 * K * AHV_K;

const AHV_PILL_H: f32 = 20.0 * K * AHV_K;

const AHV_PILL_RIGHT: f32 = 7.0 * K * AHV_K;

const AHV_PILL_SIZE: f32 = 13.0 * K * AHV_K;

const AHV_SCORE_SIZE: f32 = 16.0 * K * AHV_K;

const AHV_SCORE_BASE: f32 = 234.0 * K * AHV_K;

pub(super) const AHV_JUDGE_SIZE: f32 = 12.0 * K * AHV_K;

pub(super) const AHV_JUDGE_BASE: f32 = 234.0 * K * AHV_K;

const AHV_GRADE_R: f32 = 19.0 * K * AHV_K;

const AHV_GRADE_INSET: f32 = 21.0 * K * AHV_K;

const AHV_GRADE_SIZE: f32 = 18.0 * K * AHV_K;

const AHV_SLOT_SIZE: f32 = 11.0 * K * AHV_K;

const AHV_BAR_INSET: f32 = 7.0 * K * AHV_K;

const AHV_TICK: f32 = 12.0 * K * AHV_K;

const AHV_HEAD_X0: f32 = CG_HEAD_X0 * AHV_K;

const AHV_HEAD_T: f32 = CG_HEAD_T * AHV_K;

const AHV_TALL: f32 = CG_TALL * AHV_K;

const AHV_HEAD_TITLE_SIZE: f32 = 46.0 * K * AHV_K;

const AHV_HEAD_TITLE_BASE: f32 = 104.0 * K * AHV_K;

const AHV_HEAD_TITLE_X: f32 = AHV_HEAD_X0 + 56.0 * K * AHV_K;

const AHV_CHIP_TOP: f32 = 124.0 * K * AHV_K;

const AHV_CHIP_H: f32 = 32.0 * K * AHV_K;

const AHV_CHIP_SIZE: f32 = 16.0 * K * AHV_K;

const AHV_CHIP_PAD_X: f32 = 14.0 * K * AHV_K;

const AHV_CHIP_GAP: f32 = 9.0 * K * AHV_K;

const AHV_CHIP_X0: f32 = AHV_HEAD_TITLE_X;

const AHV_PLAYER_PAD_RIGHT: f32 = 56.0 * K * AHV_K;

const AHV_PLAYER_SCALE: f32 = 1.25;

pub(super) const AHV_BAND_GAP: f32 = 34.0 * K * AHV_K;

const AHV_FOOT_GAP: f32 = CG_FOOT_GAP * AHV_K;

pub(super) const AHV_FOOT_H: f32 = CG_FOOT_H * AHV_K;

const AHV_FOOT_PAD: f32 = CG_FOOT_PAD * AHV_K;

const AHV_FOOT_SIZE: f32 = 16.0 * K * AHV_K;

pub(super) const AHV_CONTENT_Y: f32 = CG_CONTENT_Y * AHV_K;

const AHV_TITLE_TEXT: &str = "CHART COMPLETION";


pub(super) fn grade_label(grade: Grade) -> &'static str {
    match grade {
        Grade::ExPlus => "EX+",
        Grade::Pm => "PM",
        Grade::Fr => "FR",
        Grade::Ex => "EX",
        Grade::Aa => "AA",
        Grade::A => "A",
        Grade::B => "B",
        Grade::C => "C",
        Grade::D => "D",
    }
}

fn ahv_label(constant: f64) -> String {
    let tenth = (constant * 10.0).round() as i64;
    format!("{}.{}", tenth.div_euclid(10), tenth.rem_euclid(10))
}

fn clear_rank(record: &AhvRecord) -> i32 {
    record.clear_type.unwrap_or(0)
}

fn ahv_record_order(left: &AhvRecord, right: &AhvRecord) -> std::cmp::Ordering {
    table_band_key(right.constant)
        .cmp(&table_band_key(left.constant))
        .then_with(|| right.played().cmp(&left.played()))
        .then_with(|| loss_asc(left.sort_loss(), right.sort_loss()))
        .then_with(|| diff_display_weight(left.difficulty).cmp(&diff_display_weight(right.difficulty)))
        .then_with(|| clear_rank(right).cmp(&clear_rank(left)))
        .then_with(|| title_key(&left.title).cmp(&title_key(&right.title)))
        .then_with(|| left.song_id.cmp(&right.song_id))
}

pub(super) fn ahv_groups(input: &AhvInput) -> Vec<(String, Vec<&AhvRecord>)> {
    let mut ordered: Vec<&AhvRecord> = input.records.iter().collect();
    ordered.sort_by(|left, right| ahv_record_order(left, right));
    let mut groups: Vec<(String, Vec<&AhvRecord>)> = Vec::new();
    for record in ordered {
        let label = ahv_label(record.constant);
        let same = matches!(groups.last(), Some((last, _)) if *last == label);
        if same {
            if let Some((_, records)) = groups.last_mut() {
                records.push(record);
            }
            continue;
        }
        groups.push((label, vec![record]));
    }
    groups
}

fn ahv_rows(count: usize) -> usize {
    count.div_ceil(AHV_COLS)
}

pub(super) fn ahv_section_h(count: usize) -> f32 {
    let rows = ahv_rows(count);
    if rows == 0 {
        return 0.0;
    }
    rows as f32 * AHV_CARD_H + (rows as f32 - 1.0) * AHV_GAP_Y
}

pub(super) fn ahv_layout(groups: &[(String, usize)]) -> AhvLayout {
    let mut layout = AhvLayout::default();
    if groups.is_empty() {
        layout.foot_y = AHV_CONTENT_Y + CG_FOOT_GAP + CG_FOOT_H;
        layout.height = layout.foot_y + CG_FOOT_PAD;
        return layout;
    }
    let mut y = AHV_CONTENT_Y;
    let last = groups.len();
    for (index, (label, count)) in groups.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        let height = ahv_section_h(*count);
        let mut band = AhvBandPlan {
            label: label.clone(),
            rail: area(AHV_LEFT, y, AHV_RAIL_W, height),
            ..AhvBandPlan::default()
        };
        for item in 0..*count {
            let col = item % AHV_COLS;
            let row = item / AHV_COLS;
            band.cards.push(area(
                AHV_COL_X0 + col as f32 * AHV_PITCH_X,
                y + row as f32 * AHV_PITCH_Y,
                AHV_CARD_W,
                AHV_CARD_H,
            ));
        }
        if *count % AHV_COLS != 0 {
            let last_top = y + (ahv_rows(*count) as f32 - 1.0) * AHV_PITCH_Y;
            for col in (*count % AHV_COLS)..AHV_COLS {
                band.slots.push(area(
                    AHV_COL_X0 + col as f32 * AHV_PITCH_X,
                    last_top,
                    AHV_CARD_W,
                    AHV_CARD_H,
                ));
            }
        }
        layout.bands.push(band);
        y += height;
        if index + 1 < last {
            y += AHV_BAND_GAP;
        }
    }
    layout.foot_y = y + AHV_FOOT_GAP + AHV_FOOT_H / 2.0;
    layout.height = y + AHV_FOOT_GAP + AHV_FOOT_H + AHV_FOOT_PAD;
    layout
}

pub fn ahv_size(input: &AhvInput) -> (i32, i32) {
    let groups = ahv_groups(input);
    let ins: Vec<(String, usize)> = groups
        .iter()
        .map(|(label, records)| (label.clone(), records.len()))
        .collect();
    let layout = ahv_layout(&ins);
    (AHV_WIDTH, clamp_height(layout.height))
}

pub fn ahv_request(input: &AhvInput) -> RenderRequest {
    let (width, height) = ahv_size(input);
    request_for(width, height)
}

pub fn ahv_card(input: AhvInput) -> RenderCard {
    let request = ahv_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Ahv.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint_page("ahv", crate::cards::theme::ThemePage::Score, &input.theme, &input);
    RenderCard::new(request, label, move |kit| paint_ahv(kit, &input)).with_cache_key(cache_key)
}

fn ahv_chips(kit: &CanvasKit<'_>, origin_x: f32, origin_y: f32, texts: &[(String, bool)]) {
    let mut x = AHV_CHIP_X0 - origin_x;
    let y = AHV_CHIP_TOP - origin_y;
    for (text, dark) in texts {
        let ink = if *dark { hand::PAPER } else { hand::PENCIL };
        let style = hand::hand(AHV_CHIP_SIZE, ink);
        let width = sketch::text_width(kit, &style, text) + 2.0 * AHV_CHIP_PAD_X;
        let box_ = area(x, y, width, AHV_CHIP_H);
        let seed = hand::seed_of(box_.left(), box_.top(), 13);
        let points = hand::wobble(box_, seed, 1.3);
        if *dark {
            hand::fill_shape(kit, &points, hand::PENCIL);
        } else {
            hand::fill_shape(kit, &points, hand::PAPER);
            hand::dash_shape(kit, &points, 1.5, 6.0, 4.5, hand::fade(hand::PENCIL, 0x9E));
        }
        sketch::text(
            kit,
            &style,
            text,
            box_.left() + AHV_CHIP_PAD_X,
            box_.top() + AHV_CHIP_H / 2.0 + AHV_CHIP_SIZE * 0.36,
            ink,
        );
        x += width + AHV_CHIP_GAP;
    }
}

fn ahv_header(kit: &CanvasKit<'_>, chips: &[(String, bool)], badge: &PlayerBadge) {
    let box_ = area(AHV_HEAD_X0, AHV_HEAD_T, AHV_RIGHT - AHV_HEAD_X0, AHV_TALL);
    let seed = hand::seed_of(box_.left(), box_.top(), 5);
    let title = hand::hand(AHV_HEAD_TITLE_SIZE, hand::PENCIL);
    let width = sketch::text_width(kit, &title, AHV_TITLE_TEXT);
    let swipe = area(
        AHV_HEAD_TITLE_X - 6.0 * K * AHV_K,
        AHV_HEAD_TITLE_BASE - AHV_HEAD_TITLE_SIZE * 0.34,
        width + 12.0 * K * AHV_K,
        AHV_HEAD_TITLE_SIZE * 0.48,
    );
    hand::dash_box(
        kit,
        box_,
        seed,
        2.6,
        AHV_LINE * 1.1,
        10.0 * K * AHV_K,
        8.0 * K * AHV_K,
        hand::fade(hand::PENCIL, 0xB4),
    );
    hand::swipe(kit, swipe, seed ^ 0x11, hand::fade(hand::AMBER, 0x42));
    sketch::text(
        kit,
        &title,
        AHV_TITLE_TEXT,
        AHV_HEAD_TITLE_X,
        AHV_HEAD_TITLE_BASE,
        hand::PENCIL,
    );
    let under = hand::wave_points(
        AHV_HEAD_TITLE_X,
        AHV_HEAD_TITLE_X + width * 1.03,
        AHV_HEAD_TITLE_BASE + 10.0 * K * AHV_K,
        1.9 * K * AHV_K,
        seed ^ 0x22,
    );
    hand::stroke_shape(kit, &under, AHV_LINE * 1.2, hand::VERMILION);
    let spine_x = box_.left() + 26.0 * K * AHV_K;
    let spine = [
        (spine_x + 1.8, box_.top() + 28.0 * K * AHV_K),
        (spine_x - 1.4, box_.center_y()),
        (spine_x + 1.2, box_.bottom() - 28.0 * K * AHV_K),
    ];
    hand::stroke_shape(kit, &spine, 4.6 * K * AHV_K, hand::VERMILION);
    ahv_chips(kit, 0.0, 0.0, chips);
    player_block(
        kit,
        badge,
        box_.left() + box_.width() - AHV_PLAYER_PAD_RIGHT,
        box_.center_y(),
        AHV_PLAYER_SCALE,
    );
}

pub(super) fn ahv_judge_text(record: &AhvRecord) -> String {
    if !record.played() {
        return String::new();
    }
    if !record.has_judgement {
        return String::from("");
    }
    let mut pure = format!("P{}", record.pure_value());
    if let Some(shiny) = record.shiny {
        if shiny > 0 {
            pure.push_str(&format!("(-{})", record.pure_value() - shiny));
        }
    }
    format!("{pure} F{} L{}", record.far, record.lost)
}

pub(super) fn ahv_grade_text(grade: Option<Grade>, band: AhvBand) -> String {
    match grade {
        Some(grade) => grade_label(grade).to_string(),
        None => band.short().to_string(),
    }
}

fn ahv_badge(kit: &CanvasKit<'_>, card: Rect, record: &AhvRecord, band: AhvBand, seed: u32) {
    let cx = card.right() - AHV_GRADE_INSET;
    let cy = card.top() + AHV_COVER_H - AHV_GRADE_INSET;
    let ink = crate::cards::pages::b50::clear_tick_ink(record.clear_type, record.score);
    deco::badge(
        kit,
        cx,
        cy,
        AHV_GRADE_R,
        AHV_GRADE_R * 0.9,
        seed,
        AHV_LINE * 1.2,
        ink,
    );
    let style = hand::hand(AHV_GRADE_SIZE, ink);
    sketch::text_center(
        kit,
        &style,
        &ahv_grade_text(record.grade, band),
        cx,
        cy + AHV_GRADE_SIZE * 0.34,
        ink,
    );
}

fn ahv_mist(kit: &CanvasKit<'_>, cover: Rect, key: &str, clip: &[(f32, f32)]) {
    let mist = hand::fade(hand::PAPER, 0xCE);
    hand::clip_shape(kit, clip, || {
        if key.is_empty() || kit.draw_asset_cover(key, cover, 0.0).is_err() {
            hand::fill_shape(kit, clip, hand::fade(hand::PENCIL, 0x12));
            return;
        }
        kit.fill_rect(cover, mist);
    });
}

fn ahv_card_paint(kit: &CanvasKit<'_>, card: Rect, record: &AhvRecord, band: AhvBand) {
    let played = record.played();
    let seed = hand::seed_of(card.left(), card.top(), 17);
    let face = if played { hand::PAPER } else { hand::PAPER_DIM };
    let face_tag = if played { "paper" } else { "dim" };
    let points = hand::wobble(card, seed, 1.5);
    let bar_top = card.top() + AHV_ROW2_TOP;
    deco::card_base(kit, card, seed, face, face_tag, AHV_SHADOW, |pen, local| {
        let points = hand::wobble(local, seed, 1.5);
        hand::clip_shape(pen, &points, || {
            pen.fill_rect(
                area(
                    local.left(),
                    local.top() + AHV_ROW2_TOP,
                    AHV_CARD_W,
                    AHV_ROW2_H + AHV_TICK,
                ),
                hand::fade(hand::PENCIL, 0x0D),
            );
        });
    });
    let cover = area(card.left(), card.top(), AHV_CARD_W, AHV_COVER_H);
    if played {
        hand::clip_shape(kit, &points, || {
            if kit
                .draw_asset_cover(&record.jacket_key(), cover, 0.0)
                .is_err()
            {
                hand::fill_shape(kit, &points, hand::fade(hand::PENCIL, 0x12));
            }
        });
    } else {
        ahv_mist(kit, cover, &record.jacket_key(), &points);
    }
    let tone = match played {
        true => hand::muted(record.difficulty),
        false => Tone {
            bg: hand::fade(hand::PENCIL, 0x4D),
        },
    };
    let tag = match record.loss {
        Some(loss) => format!("LS {loss:.3}"),
        None => record.difficulty.as_str().to_string(),
    };
    cg_card_tag(kit, card, &tag, tone, AHV_K);
    let title_ink = match played {
        true => hand::PENCIL,
        false => hand::fade(hand::PENCIL, 0x70),
    };
    let title_style = hand::serif_bold(AHV_TITLE_SIZE, title_ink);
    let title = sketch::ellipsize(kit, &title_style, &record.title, AHV_TITLE_MAX);
    sketch::text(
        kit,
        &title_style,
        &title,
        card.left() + AHV_INFO_PAD,
        card.top() + AHV_TITLE_BASE,
        title_ink,
    );
    let divider = hand::wave_points(
        card.left() + AHV_BAR_INSET,
        card.right() - AHV_BAR_INSET,
        bar_top,
        1.1 * K * AHV_K,
        seed ^ 0x44,
    );
    hand::stroke_shape(kit, &divider, 1.3 * K * AHV_K, hand::fade(hand::PENCIL, 0x42));
    let pill = area(
        card.right() - AHV_PILL_RIGHT - AHV_PILL_W,
        card.top() + AHV_COVER_H + (AHV_ROW1_H - AHV_PILL_H) / 2.0,
        AHV_PILL_W,
        AHV_PILL_H,
    );
    if !played {
        sketch::text_center(
            kit,
            &hand::hand(AHV_SLOT_SIZE, hand::fade(hand::PENCIL, 0x5C)),
            "N O T   R E C O R D E D",
            card.left() + AHV_CARD_W / 2.0,
            bar_top + AHV_ROW2_H / 2.0 + AHV_SLOT_SIZE * 0.36,
            hand::fade(hand::PENCIL, 0x5C),
        );
        let seed = hand::seed_of(pill.left(), pill.top(), 23);
        hand::dash_shape(
            kit,
            &hand::wobble(pill, seed, 1.0),
            1.4 * K * AHV_K,
            5.0 * K * AHV_K,
            3.5 * K * AHV_K,
            hand::fade(hand::PENCIL, 0x50),
        );
        sketch::text_center(
            kit,
            &hand::serif_bold(AHV_PILL_SIZE, hand::fade(hand::PENCIL, 0x66)),
            "0.0000",
            pill.center_x(),
            pill.center_y() + AHV_PILL_SIZE * 0.36,
            hand::fade(hand::PENCIL, 0x66),
        );
        deco::corner(kit, card, AHV_TICK, seed, hand::fade(hand::PENCIL, 0x2E));
        return;
    }
    let seed = hand::seed_of(pill.left(), pill.top(), 23);
    hand::dash_shape(
        kit,
        &hand::wobble(pill, seed, 1.0),
        1.5 * K * AHV_K,
        5.0 * K * AHV_K,
        3.5 * K * AHV_K,
        hand::fade(hand::LAKE, 0xD0),
    );
    let rating = record.rating_value();
    if rating > 0.0 {
        sketch::text_center(
            kit,
            &hand::serif_bold(AHV_PILL_SIZE, hand::LAKE),
            &format!("{rating:.4}"),
            pill.center_x(),
            pill.center_y() + AHV_PILL_SIZE * 0.36,
            hand::LAKE,
        );
    }
    sketch::text(
        kit,
        &hand::serif_bold(AHV_SCORE_SIZE, hand::PENCIL),
        &thousands(record.score),
        card.left() + AHV_INFO_PAD,
        card.top() + AHV_SCORE_BASE,
        hand::PENCIL,
    );
    let judge_ink = hand::fade(hand::PENCIL, 0x8C);
    sketch::text_right(
        kit,
        &hand::serif(AHV_JUDGE_SIZE, judge_ink),
        &ahv_judge_text(record),
        card.right() - AHV_INFO_PAD,
        card.top() + AHV_JUDGE_BASE,
        judge_ink,
    );
    ahv_badge(kit, card, record, band, seed ^ 0x55);
    deco::corner(kit, card, AHV_TICK, seed, hand::fade(tone.bg, 0xD8));
    hand::stroke_closed(kit, &points, AHV_LINE, hand::PENCIL);
}

pub fn paint_ahv(kit: &CanvasKit<'_>, input: &AhvInput) {
    let groups = ahv_groups(input);
    let ins: Vec<(String, usize)> = groups
        .iter()
        .map(|(label, records)| (label.clone(), records.len()))
        .collect();
    let layout = ahv_layout(&ins);
    let width = AHV_WIDTH as f32;
    let height = ahv_size(input).1 as f32;
    kit.fill_rect(area(0.0, 0.0, width, height), hand::PAPER);
    let matched = input.records.len();
    let played = input
        .records
        .iter()
        .filter(|record| record.played())
        .count();
    let loss: f64 = input.records.iter().filter_map(|record| record.loss).sum();
    let mut chips = cond_chips(&input.subtitle, "ALL");
    if matched > 0 {
        chips.push((format!("CHARTS  {matched}"), false));
        chips.push((format!("RECORDS  {played}"), false));
        chips.push((format!("TOTAL LOSS  {loss:.3}"), false));
    }
    ahv_header(kit, &chips, &input.badge);
    for (index, plan) in layout.bands.iter().enumerate() {
        let Some((label, records)) = groups.get(index) else {
            break;
        };
        let table_band = TableBand {
            top_label: plan.label.clone(),
            bot_label: plan.label.clone(),
            top: plan.rail.top(),
            bottom: plan.rail.bottom(),
            seq: 0,
            rail: plan.rail,
            cards: plan.cards.clone(),
            slots: plan.slots.clone(),
        };
        cg_rail(kit, &table_band, label, label, false, AHV_K);
        for slot in &plan.slots {
            cg_locked(kit, area(slot.left(), slot.top(), AHV_CARD_W, AHV_CARD_H));
        }
        for (item, card) in plan.cards.iter().enumerate() {
            if let Some(record) = records.get(item) {
                ahv_card_paint(kit, *card, record, record.band());
            }
        }
    }
    let foot_mid = layout.foot_y + AHV_FOOT_H - 6.0 * K * AHV_K;
    let left = match input.generated_at.as_deref() {
        Some(stamp) => format!("Created At {stamp}"),
        None => String::from("Created At"),
    };
    sketch::text(
        kit,
        &hand::serif(AHV_FOOT_SIZE, hand::fade(hand::PENCIL, 0x70)),
        &left,
        AHV_LEFT,
        foot_mid,
        hand::fade(hand::PENCIL, 0x70),
    );
    sketch::text_right(
        kit,
        &hand::hand(AHV_FOOT_SIZE, hand::fade(hand::PENCIL, 0x8C)),
        FOOT_SIGN,
        AHV_RIGHT,
        foot_mid,
        hand::fade(hand::PENCIL, 0x8C),
    );
}

pub fn ahv_badge_rect(card: Rect) -> Rect {
    area(
        card.right() - AHV_GRADE_INSET - AHV_GRADE_R,
        card.top() + AHV_COVER_H - AHV_GRADE_INSET - AHV_GRADE_R,
        AHV_GRADE_R * 2.0,
        AHV_GRADE_R * 2.0,
    )
}

pub fn ahv_flag_rect(card: Rect) -> Rect {
    area(
        card.right() - AHV_TICK,
        card.bottom() - AHV_TICK,
        AHV_TICK,
        AHV_TICK,
    )
}

pub fn ahv_card_pos(index: usize, top: f32) -> Rect {
    let col = index % AHV_COLS;
    let row = index / AHV_COLS;
    area(
        AHV_COL_X0 + col as f32 * AHV_PITCH_X,
        top + row as f32 * AHV_PITCH_Y,
        AHV_CARD_W,
        AHV_CARD_H,
    )
}

pub fn ahv_body(input: &AhvInput) -> f32 {
    let groups = ahv_groups(input);
    let ins: Vec<(String, usize)> = groups
        .iter()
        .map(|(label, records)| (label.clone(), records.len()))
        .collect();
    ahv_layout(&ins).height
}

use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};
use crate::model::{Grade, diff_display_weight};

pub const AHV_WIDTH: i32 = CG_CANVAS_W;

pub(super) const AHV_CARD_W: f32 = 174.0 * K;

const AHV_S: f32 = AHV_CARD_W / 188.0;

pub(super) const AHV_COVER_H: f32 = AHV_CARD_W;

pub(super) const AHV_ROW1_H: f32 = 26.0 * K;

pub(super) const AHV_ROW2_H: f32 = 24.0 * K;

pub(super) const AHV_CARD_H: f32 = AHV_COVER_H + AHV_ROW1_H + AHV_ROW2_H;

const AHV_GAP_X: f32 =
    (CG_RIGHT - CG_COL_X0 - CG_COLS as f32 * AHV_CARD_W) / (CG_COLS as f32 - 1.0);

const AHV_GAP_Y: f32 = 10.0 * K;

const AHV_PITCH_X: f32 = AHV_CARD_W + AHV_GAP_X;

const AHV_PITCH_Y: f32 = AHV_CARD_H + AHV_GAP_Y;

const AHV_SHADOW: f32 = 5.0 * AHV_S;

pub(super) const AHV_INFO_PAD: f32 = 8.0 * AHV_S;

pub(super) const AHV_ROW2_TOP: f32 = AHV_COVER_H + AHV_ROW1_H;

pub(super) const AHV_TITLE_SIZE: f32 = 16.0 * K;

const AHV_TITLE_BASE: f32 = 208.0 * AHV_S;

const AHV_PILL_W: f32 = 54.0 * AHV_S;

const AHV_PILL_H: f32 = 20.0 * AHV_S;

const AHV_PILL_RIGHT: f32 = 7.0 * AHV_S;

pub(super) const AHV_PILL_SIZE: f32 = 13.0 * K;

pub(super) const AHV_SCORE_SIZE: f32 = 16.0 * AHV_S;

pub(super) const AHV_SCORE_BASE: f32 = 234.0 * AHV_S;

const AHV_GRADE_R: f32 = 19.0 * AHV_S;

const AHV_GRADE_INSET: f32 = 21.0 * AHV_S;

pub(super) const AHV_GRADE_SIZE: f32 = 18.0 * AHV_S;

pub(super) const AHV_SLOT_SIZE: f32 = 13.0 * K;

const AHV_BAR_INSET: f32 = 7.0 * AHV_S;

pub(super) const AHV_TICK: f32 = 12.0 * AHV_S;

pub(super) const AHV_BAND_GAP: f32 = 24.0 * K;

const AHV_TITLE_TEXT: &str = "CHART COMPLETION";

const AHV_RULE: PlateRule = PlateRule {
    inset: AHV_BAR_INSET,
    y: AHV_ROW2_TOP,
    amp: 1.1 * K,
    thick: 1.3 * K,
    ink: Color::new(0x2C, 0x2C, 0x2C, 0x42),
};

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
    count.div_ceil(CG_COLS)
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
        layout.foot_y = CG_CONTENT_Y + CG_FOOT_GAP + CG_FOOT_H;
        layout.height = layout.foot_y + CG_FOOT_PAD;
        return layout;
    }
    let mut y = CG_CONTENT_Y;
    let last = groups.len();
    for (index, (label, count)) in groups.iter().enumerate() {
        if *count == 0 {
            continue;
        }
        let height = ahv_section_h(*count);
        let mut band = AhvBandPlan {
            label: label.clone(),
            rail: area(CG_LEFT, y, CG_RAIL_W, height),
            ..AhvBandPlan::default()
        };
        for item in 0..*count {
            let col = item % CG_COLS;
            let row = item / CG_COLS;
            band.cards.push(area(
                CG_COL_X0 + col as f32 * AHV_PITCH_X,
                y + row as f32 * AHV_PITCH_Y,
                AHV_CARD_W,
                AHV_CARD_H,
            ));
        }
        if *count % CG_COLS != 0 {
            let last_top = y + (ahv_rows(*count) as f32 - 1.0) * AHV_PITCH_Y;
            for col in (*count % CG_COLS)..CG_COLS {
                band.slots.push(area(
                    CG_COL_X0 + col as f32 * AHV_PITCH_X,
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
    layout.foot_y = y + CG_FOOT_GAP + CG_FOOT_H / 2.0;
    layout.height = y + CG_FOOT_GAP + CG_FOOT_H + CG_FOOT_PAD;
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

pub(super) fn ahv_grade_text(grade: Option<Grade>, band: AhvBand) -> String {
    match grade {
        Some(grade) => grade_label(grade).to_string(),
        None => band.short().to_string(),
    }
}

fn ahv_pill(card: Rect) -> Rect {
    area(
        card.right() - AHV_PILL_RIGHT - AHV_PILL_W,
        card.top() + AHV_COVER_H + (AHV_ROW1_H - AHV_PILL_H) / 2.0,
        AHV_PILL_W,
        AHV_PILL_H,
    )
}

fn ahv_badge(
    kit: &CanvasKit<'_>,
    card: Rect,
    record: &AhvRecord,
    band: AhvBand,
    seed: u32,
    texts: &mut TextBatch,
) {
    let cx = card.right() - AHV_GRADE_INSET;
    let cy = card.top() + AHV_COVER_H - AHV_GRADE_INSET;
    let ink = crate::cards::pages::b50::clear_tick_ink(record.clear_type, record.score);
    deco::badge(
        kit,
        (cx, cy),
        (AHV_GRADE_R, AHV_GRADE_R * 0.9),
        seed,
        AHV_GRADE_R * 0.12,
        ink,
    );
    texts.centered(
        kit,
        &hand::number(AHV_GRADE_SIZE, ink),
        &ahv_grade_text(record.grade, band),
        cx,
        cy + AHV_GRADE_SIZE * 0.34,
    );
}

fn ahv_tag(record: &AhvRecord) -> String {
    match record.loss {
        Some(loss) => format!("LS {loss:.3}"),
        None => record.difficulty.as_str().to_string(),
    }
}

fn ahv_card_plate(
    kit: &CanvasKit<'_>,
    card: Rect,
    record: &AhvRecord,
    tag: &str,
    plates: &mut CardPlates,
) -> Rect {
    let played = record.played();
    let seed = hand::seed_of(card.left(), card.top(), 17);
    let tone = hand::muted(record.difficulty);
    let tag_box = card_tag_box(kit, card, tag);
    plates.push(card, seed, AHV_SHADOW, played, AHV_RULE);
    plates.push_bar(area(
        card.left(),
        card.top() + AHV_ROW2_TOP,
        AHV_CARD_W,
        AHV_ROW2_H,
    ));
    let pill = ahv_pill(card);
    plates.push_pill(pill, hand::seed_of(pill.left(), pill.top(), 23), played);
    if !tag.is_empty() {
        plates.push_tag(tag_box, seed, tone.bg);
    }
    plates.push_corner(card, AHV_TICK, seed, tone.bg);
    tag_box
}

fn ahv_card_text(
    kit: &CanvasKit<'_>,
    entry: &CardEntry<'_, AhvRecord>,
    texts: &mut TextBatch,
) {
    let card = entry.card;
    let record = entry.item;
    let played = record.played();
    let band = record.band();
    card_tag_text(kit, entry.tag_box, &entry.tag, texts);
    let pill = ahv_pill(card);
    let title_ink = if played { hand::PENCIL } else { CG_DIM_INK };
    let style = hand::sans_bold(AHV_TITLE_SIZE, title_ink);
    let title_room = (pill.left() - card.left() - AHV_INFO_PAD * 1.5).max(0.0);
    let title = sketch::ellipsize(kit, &style, &record.title, title_room);
    texts.push(
        kit,
        &style,
        &title,
        card.left() + AHV_INFO_PAD,
        card.top() + AHV_TITLE_BASE,
    );
    if !played {
        texts.centered(
            kit,
            &hand::sans_bold(AHV_SLOT_SIZE, CG_DIM_INK),
            "NOT RECORDED",
            card.center_x(),
            card.top() + AHV_ROW2_TOP + AHV_ROW2_H / 2.0 + AHV_SLOT_SIZE * 0.36,
        );
        texts.centered(
            kit,
            &hand::sans_bold(AHV_PILL_SIZE, CG_DIM_INK),
            "0.0000",
            pill.center_x(),
            pill.center_y() + AHV_PILL_SIZE * 0.36,
        );
        return;
    }
    let rating = record.rating_value();
    if rating > 0.0 {
        texts.centered(
            kit,
            &hand::number(AHV_PILL_SIZE, hand::LAKE),
            &format!("{rating:.4}"),
            pill.center_x(),
            pill.center_y() + AHV_PILL_SIZE * 0.36,
        );
    }
    texts.push(
        kit,
        &hand::number(AHV_SCORE_SIZE, hand::PENCIL),
        &thousands(record.score),
        card.left() + AHV_INFO_PAD,
        card.top() + AHV_SCORE_BASE,
    );
    ahv_badge(kit, card, record, band, hand::seed_of(card.left(), card.top(), 17) ^ 0x55, texts);
}

fn ahv_cover(kit: &CanvasKit<'_>, record: &AhvRecord, cover: Rect) -> bool {
    draw_jacket(kit, &record.jacket_key(), cover)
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
    page_header(kit, AHV_TITLE_TEXT, &chips, Some(&input.badge), false);
    let mut plates = CardPlates::new();
    let mut cards: Vec<CardEntry<'_, AhvRecord>> = Vec::with_capacity(input.records.len());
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
        cg_rail(kit, &table_band, label, label, false);
        for slot in &plan.slots {
            cg_locked(kit, area(slot.left(), slot.top(), AHV_CARD_W, AHV_CARD_H));
        }
        for (item, card) in plan.cards.iter().enumerate() {
            let Some(record) = records.get(item) else {
                continue;
            };
            let tag = ahv_tag(record);
            let tag_box = ahv_card_plate(kit, *card, record, &tag, &mut plates);
            cards.push(CardEntry {
                card: *card,
                item: record,
                tag,
                tag_box,
            });
        }
    }
    plates.draw(kit, || {
        let mut missing: Vec<Rect> = Vec::new();
        let mut mist: Vec<Rect> = Vec::new();
        for entry in &cards {
            let cover = area(entry.card.left(), entry.card.top(), AHV_CARD_W, AHV_COVER_H);
            if !ahv_cover(kit, entry.item, cover) {
                missing.push(cover);
            } else if !entry.item.played() {
                mist.push(cover);
            }
        }
        kit.fill_rects_batch(&missing, hand::fade(hand::PENCIL, 0x12));
        kit.fill_rects_batch(&mist, hand::fade(hand::PENCIL, 0x7A));
    });
    let mut texts = TextBatch::new();
    for entry in &cards {
        ahv_card_text(kit, entry, &mut texts);
    }
    texts.flush(kit);
    let foot_mid = layout.foot_y + CG_FOOT_H - 6.0 * K;
    let left = match input.generated_at.as_deref() {
        Some(stamp) => format!("Created At {stamp}"),
        None => String::from("Created At"),
    };
    sketch::text(
        kit,
        &hand::label(CG_FOOT_SIZE, hand::fade(hand::PENCIL, 0x70)),
        &left,
        CG_LEFT,
        foot_mid,
        hand::fade(hand::PENCIL, 0x70),
    );
    sketch::text_right(
        kit,
        &hand::hand(CG_FOOT_SIZE, hand::fade(hand::PENCIL, 0x8C)),
        FOOT_SIGN,
        CG_RIGHT,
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
    let col = index % CG_COLS;
    let row = index / CG_COLS;
    area(
        CG_COL_X0 + col as f32 * AHV_PITCH_X,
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

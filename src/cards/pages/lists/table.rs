use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};
use crate::model::{Difficulty, Grade, diff_display_weight};

pub const TABLE_WIDTH: i32 = CG_CANVAS_W;

pub(super) const CG_CARD_W: f32 = 172.0 * K;

const CG_S: f32 = CG_CARD_W / 206.0;

pub(super) const CG_COVER_H: f32 = CG_CARD_W;

const CG_PLATE_H: f32 = 42.0 * K;

pub(super) const CG_CARD_H: f32 = CG_COVER_H + CG_PLATE_H;

const CG_GAP_X: f32 =
    (CG_RIGHT - CG_COL_X0 - CG_COLS as f32 * CG_CARD_W) / (CG_COLS as f32 - 1.0);

pub(super) const CG_GAP_Y: f32 = 11.0 * K;

const CG_GROUP_GAP: f32 = 20.0 * K;

const CG_PITCH_X: f32 = CG_CARD_W + CG_GAP_X;

const CG_PITCH_Y: f32 = CG_CARD_H + CG_GAP_Y;

const CG_TILE_COLS: usize = CG_COLS;

pub(super) const CG_TILE_CARD_W: f32 =
    ((CG_RIGHT - CG_LEFT - (CG_TILE_COLS as f32 - 1.0) * CG_GAP_X) / CG_TILE_COLS as f32) as i32
        as f32;

pub(super) const CG_STRIP_H: f32 = 34.0 * CG_S;

pub(super) const CG_TILE_H: f32 = CG_TILE_CARD_W + CG_PLATE_H + CG_STRIP_H;

const CG_TILE_PITCH_X: f32 = CG_TILE_CARD_W + CG_GAP_X;

pub(super) const CG_TILE_PITCH_Y: f32 = CG_TILE_H + CG_GAP_Y;

const CG_STRIP_DIFF_SIZE: f32 = 13.0 * K;

const CG_STRIP_CONST_SIZE: f32 = 15.0 * K;

const CG_STRIP_TICK: f32 = 3.0 * K;

const CG_STRIP_DIFF_BASE: f32 = 12.0 * K;

const CG_STRIP_CONST_BASE: f32 = 25.0 * K;

const CG_TITLE_PAD: f32 = 17.0 * CG_S;

pub(super) const CG_CARD_TITLE_SIZE: f32 = 16.0 * K;

const CG_CARD_TITLE_W: f32 = CG_CARD_W - 2.0 * CG_TITLE_PAD;

pub(super) const CG_TICK: f32 = 12.0 * CG_S;

const CG_SHADOW: f32 = 5.0 * CG_S;

pub(super) const CG_SCORE_SIZE: f32 = 13.0 * K;

pub(super) const CG_GRADE_SIZE: f32 = 13.0 * K;

const CG_SCORE_PAD_X: f32 = 8.0 * K;

const CG_STACK_GAP: f32 = 3.0 * K;

const TABLE_TITLE_TEXT: &str = "CHART CONSTANTS";

pub(super) const TABLE_FOOTER_CHARTS: &str = "VIEW  CHARTS  //  BANDED BY CONSTANT";

pub(super) const TABLE_FOOTER_SONGS: &str = "VIEW  SONGS  //  SORTED BY MAX CONSTANT";

const CHART_RULE: PlateRule = PlateRule {
    inset: CG_TITLE_PAD,
    y: CG_COVER_H + CG_PLATE_H * 0.82,
    amp: 1.2 * K,
    thick: 1.4 * K,
    ink: Color::new(0x34, 0x98, 0xDB, 0xB4),
};

pub const TABLE_CELL_ORDER: [Difficulty; 5] = [
    Difficulty::Past,
    Difficulty::Present,
    Difficulty::Future,
    Difficulty::Eternal,
    Difficulty::Beyond,
];

pub fn table_song_order(left: &TableSong, right: &TableSong) -> std::cmp::Ordering {
    let weight = |song: &TableSong| {
        song.top_difficulty()
            .map(diff_display_weight)
            .unwrap_or(u8::MAX)
    };
    right
        .max_constant()
        .total_cmp(&left.max_constant())
        .then_with(|| weight(left).cmp(&weight(right)))
        .then_with(|| right.second_constant().total_cmp(&left.second_constant()))
        .then_with(|| title_key(&left.title).cmp(&title_key(&right.title)))
        .then_with(|| left.song_id.cmp(&right.song_id))
}

pub fn table_songs_sorted(songs: &[TableSong]) -> Vec<TableSong> {
    let mut out = songs.to_vec();
    out.sort_by(table_song_order);
    out
}

pub fn table_band_label(constant: f64) -> String {
    let key = table_band_key(constant);
    if key < 10 {
        return String::from("—");
    }
    format!("{:.1}", key as f64 / 10.0)
}

fn table_chart_order(left: &TableChart, right: &TableChart) -> std::cmp::Ordering {
    table_band_key(right.constant)
        .cmp(&table_band_key(left.constant))
        .then_with(|| diff_display_weight(left.difficulty).cmp(&diff_display_weight(right.difficulty)))
        .then_with(|| title_key(&left.title).cmp(&title_key(&right.title)))
        .then_with(|| left.song_id.cmp(&right.song_id))
}

pub(super) fn table_groups(input: &TableInput) -> Vec<(String, Vec<&TableChart>)> {
    input
        .sheets
        .iter()
        .filter(|sheet| !sheet.charts.is_empty())
        .map(|sheet| {
            let mut charts: Vec<&TableChart> = sheet.charts.iter().collect();
            charts.sort_by(|left, right| table_chart_order(left, right));
            (sheet.band.clone(), charts)
        })
        .collect()
}

fn group_height(count: usize) -> f32 {
    let rows = count.div_ceil(CG_COLS);
    if rows == 0 {
        return 0.0;
    }
    rows as f32 * CG_CARD_H + (rows as f32 - 1.0) * CG_GAP_Y
}

fn card_rect(row_top: f32, slot: usize, index: usize) -> Rect {
    let col = (slot + index) % CG_COLS;
    let row = (slot + index) / CG_COLS;
    area(
        CG_COL_X0 + col as f32 * CG_PITCH_X,
        row_top + row as f32 * CG_PITCH_Y,
        CG_CARD_W,
        CG_CARD_H,
    )
}

fn slot_rects(row_top: f32, slot: usize) -> Vec<Rect> {
    if slot >= CG_COLS {
        return Vec::new();
    }
    (slot..CG_COLS)
        .map(|col| {
            area(
                CG_COL_X0 + col as f32 * CG_PITCH_X,
                row_top,
                CG_CARD_W,
                CG_CARD_H,
            )
        })
        .collect()
}

fn table_layout(groups: &[(String, usize)]) -> TableLayout {
    let mut layout = TableLayout::default();
    let mut y = CG_CONTENT_Y;
    let mut seq = 0;
    let mut index = 0;
    while index < groups.len() {
        let (label, count) = &groups[index];
        if *count == 0 {
            index += 1;
            continue;
        }
        if *count > CG_COLS {
            let rows = count.div_ceil(CG_COLS);
            let height = group_height(*count);
            let mut band = TableBand {
                top_label: label.clone(),
                bot_label: label.clone(),
                top: y,
                bottom: y + height,
                seq,
                rail: area(CG_LEFT, y, CG_RAIL_W, height),
                ..TableBand::default()
            };
            for k in 0..*count {
                band.cards.push(card_rect(y, 0, k));
            }
            if *count % CG_COLS != 0 {
                let last_top = y + (rows as f32 - 1.0) * CG_PITCH_Y;
                band.slots = slot_rects(last_top, *count % CG_COLS);
            }
            seq += *count;
            layout.bands.push(band);
            y += height + CG_GROUP_GAP;
            index += 1;
            continue;
        }
        let mut set: Vec<(String, usize)> = vec![(label.clone(), *count)];
        let mut total = *count;
        let mut next = index + 1;
        while next < groups.len() {
            let (other, count) = &groups[next];
            if *count == 0 {
                next += 1;
                continue;
            }
            if total + *count > CG_COLS {
                break;
            }
            set.push((other.clone(), *count));
            total += *count;
            next += 1;
        }
        let mut band = TableBand {
            top_label: set.first().map(|item| item.0.clone()).unwrap_or_default(),
            bot_label: set.last().map(|item| item.0.clone()).unwrap_or_default(),
            top: y,
            bottom: y + CG_CARD_H,
            seq,
            rail: area(CG_LEFT, y, CG_RAIL_W, CG_CARD_H),
            ..TableBand::default()
        };
        let mut col = 0;
        for (_, count) in &set {
            for k in 0..*count {
                band.cards.push(card_rect(y, col + k, 0));
            }
            col += *count;
            seq += *count;
        }
        if col < CG_COLS {
            band.slots = slot_rects(y, col);
        }
        layout.bands.push(band);
        y += CG_CARD_H + CG_GROUP_GAP;
        index = next;
    }
    let mut content = y - CG_GROUP_GAP;
    if content < CG_CONTENT_Y {
        content = CG_CONTENT_Y;
    }
    layout.foot_y = content + CG_FOOT_GAP;
    layout.height = layout.foot_y + CG_FOOT_H + CG_FOOT_PAD;
    layout
}

pub(super) fn table_bands(input: &TableInput) -> (TableLayout, Vec<(String, usize)>) {
    let groups = table_groups(input);
    let ins: Vec<(String, usize)> = groups
        .iter()
        .map(|(band, charts)| (band.clone(), charts.len()))
        .collect();
    (table_layout(&ins), ins)
}

fn tile_rect(top: f32, index: usize) -> Rect {
    let col = index % CG_TILE_COLS;
    let row = index / CG_TILE_COLS;
    area(
        CG_LEFT + col as f32 * CG_TILE_PITCH_X,
        top + row as f32 * CG_TILE_PITCH_Y,
        CG_TILE_CARD_W,
        CG_TILE_H,
    )
}

fn tile_slots(top: f32, from: usize) -> Vec<Rect> {
    if from >= CG_TILE_COLS {
        return Vec::new();
    }
    (from..CG_TILE_COLS)
        .map(|col| {
            area(
                CG_LEFT + col as f32 * CG_TILE_PITCH_X,
                top,
                CG_TILE_CARD_W,
                CG_TILE_H,
            )
        })
        .collect()
}

pub(super) fn tile_layout(count: usize) -> TileLayout {
    let mut layout = TileLayout::default();
    let mut content = CG_CONTENT_Y;
    if count > 0 {
        let rows = count.div_ceil(CG_TILE_COLS);
        for index in 0..count {
            layout.cards.push(tile_rect(CG_CONTENT_Y, index));
        }
        if let Some(rest) = count.checked_rem(CG_TILE_COLS).filter(|rest| *rest != 0) {
            let last = CG_CONTENT_Y + (rows as f32 - 1.0) * CG_TILE_PITCH_Y;
            layout.slots = tile_slots(last, rest);
        }
        content = CG_CONTENT_Y + rows as f32 * CG_TILE_H + (rows as f32 - 1.0) * CG_GAP_Y;
    }
    layout.foot_y = content + CG_FOOT_GAP;
    layout.height = layout.foot_y + CG_FOOT_H + CG_FOOT_PAD;
    layout
}

pub fn table_size(input: &TableInput) -> (i32, i32) {
    if input.mode == TableMode::Songs {
        return (TABLE_WIDTH, clamp_height(tile_layout(input.songs.len()).height));
    }
    let (layout, _) = table_bands(input);
    (TABLE_WIDTH, clamp_height(layout.height))
}

pub fn table_request(input: &TableInput) -> RenderRequest {
    let (width, height) = table_size(input);
    request_for(width, height)
}

pub fn table_card(input: TableInput) -> RenderCard {
    let request = table_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Table.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("table", &input);
    RenderCard::new(request, label, move |kit| paint_table(kit, &input)).with_cache_key(cache_key)
}

fn cover_of(kit: &CanvasKit<'_>, chart: &TableChart, cover: Rect) -> bool {
    if !chart.song_id.is_empty() {
        let key = format!(
            "jackets/{}_{}.jpg",
            chart.song_id,
            chart.difficulty.as_str().to_lowercase()
        );
        if draw_jacket(kit, &key, cover) {
            return true;
        }
    }
    draw_jacket(kit, &chart.jacket_key(), cover)
}

fn chart_tag(chart: &TableChart) -> String {
    if chart.has_constant && chart.constant > 0.0 {
        format!("{} {:.1}", chart.difficulty.as_str(), chart.constant)
    } else {
        chart.difficulty.as_str().to_string()
    }
}

struct ChartEntry<'a> {
    card: Rect,
    chart: &'a TableChart,
    tag: String,
    tag_box: Rect,
    score: String,
    score_box: Rect,
    grade: String,
    grade_box: Rect,
}

fn chart_score(chart: &TableChart) -> String {
    if chart.has_score {
        thousands(chart.score)
    } else {
        String::new()
    }
}

fn chart_grade(chart: &TableChart) -> String {
    if chart.has_score {
        Grade::from_score(chart.score).as_str().to_string()
    } else {
        String::new()
    }
}

fn tape_box(kit: &CanvasKit<'_>, right: f32, top: f32, style: &TextStyle, value: &str) -> Rect {
    let width = sketch::text_width(kit, style, value) + 2.0 * CG_SCORE_PAD_X;
    area(right - width, top, width, CG_TAG_H)
}

fn cg_chart_plate(
    kit: &CanvasKit<'_>,
    card: Rect,
    chart: &TableChart,
    tag: &str,
    score: &str,
    grade: &str,
    plates: &mut CardPlates,
) -> (Rect, Rect, Rect) {
    let tone = hand::muted(chart.difficulty);
    let seed = hand::seed_of(card.left(), card.top(), 29);
    let tag_box = card_tag_box(kit, card, tag);
    plates.push(card, seed, CG_SHADOW, true, CHART_RULE);
    if !tag.is_empty() {
        plates.push_tag(tag_box, seed, tone.bg);
    }
    let right = card.right() - CG_LINE;
    let score_box = if chart.has_score {
        let box_ = tape_box(
            kit,
            right,
            card.top() + CG_LINE,
            &hand::number(CG_SCORE_SIZE, hand::PAPER),
            score,
        );
        plates.push_tag(box_, hand::seed_of(card.right(), card.top(), 19), hand::PENCIL);
        box_
    } else {
        area(card.left(), card.top(), 0.0, 0.0)
    };
    let grade_box = if grade.is_empty() {
        area(card.left(), card.top(), 0.0, 0.0)
    } else {
        let box_ = tape_box(
            kit,
            right,
            card.top() + CG_LINE + CG_TAG_H + CG_STACK_GAP,
            &hand::sans_bold(CG_GRADE_SIZE, hand::PENCIL),
            grade,
        );
        plates.push_tag(box_, hand::seed_of(card.right(), card.top(), 23), hand::PAPER);
        box_
    };
    plates.push_corner(card, CG_TICK, seed, hand::fade(tone.bg, 0xD8));
    (tag_box, score_box, grade_box)
}

fn cg_chart_text(kit: &CanvasKit<'_>, entry: &ChartEntry<'_>, texts: &mut TextBatch) {
    card_tag_text(kit, entry.tag_box, &entry.tag, texts);
    if !entry.score.is_empty() {
        let score_style = hand::number(CG_SCORE_SIZE, hand::PAPER);
        let baseline = tape_baseline(kit, &score_style, &entry.score, entry.score_box);
        texts.push(
            kit,
            &score_style,
            &entry.score,
            entry.score_box.left() + CG_SCORE_PAD_X,
            baseline,
        );
    }
    if !entry.grade.is_empty() {
        let grade_style = hand::sans_bold(CG_GRADE_SIZE, hand::PENCIL);
        let baseline = tape_baseline(kit, &grade_style, &entry.grade, entry.grade_box);
        texts.push(
            kit,
            &grade_style,
            &entry.grade,
            entry.grade_box.left() + CG_SCORE_PAD_X,
            baseline,
        );
    }
    let ink = hand::PENCIL;
    let style = hand::sans_bold(CG_CARD_TITLE_SIZE, ink);
    let title = sketch::ellipsize(kit, &style, &entry.chart.title, CG_CARD_TITLE_W);
    texts.centered(
        kit,
        &style,
        &title,
        entry.card.center_x(),
        entry.card.top() + CG_COVER_H + CG_PLATE_H / 2.0 + CG_CARD_TITLE_SIZE * 0.34,
    );
}

pub fn paint_table(kit: &CanvasKit<'_>, input: &TableInput) {
    if input.mode == TableMode::Songs {
        paint_table_songs(kit, input);
        return;
    }
    paint_table_charts(kit, input);
}

fn paint_table_charts(kit: &CanvasKit<'_>, input: &TableInput) {
    let (layout, ins) = table_bands(input);
    let width = TABLE_WIDTH as f32;
    let height = table_size(input).1 as f32;
    kit.fill_rect(area(0.0, 0.0, width, height), hand::PAPER);
    let mut chips = cond_chips(&input.subtitle, "ALL CHARTS");
    let charts: usize = input.sheets.iter().map(|sheet| sheet.charts.len()).sum();
    if charts > 0 {
        chips.push((format!("MATCHED  {charts}"), false));
    }
    if input.library > 0 {
        chips.push((format!("TOTAL  {}", input.library), false));
    }
    page_header(kit, TABLE_TITLE_TEXT, &chips, None, true);
    let groups = table_groups(input);
    let mut flat: Vec<&TableChart> = Vec::new();
    for (_, charts) in &groups {
        flat.extend(charts.iter().copied());
    }
    let mut plates = CardPlates::new();
    let mut cards: Vec<ChartEntry<'_>> = Vec::with_capacity(flat.len());
    for band in &layout.bands {
        let from = band.seq.min(flat.len());
        let merged = band.top_label != band.bot_label;
        cg_rail(kit, band, &band.top_label, &band.bot_label, merged);
        for (index, card) in band.cards.iter().enumerate() {
            if let Some(chart) = flat.get(from + index) {
                let tag = chart_tag(chart);
                let score = chart_score(chart);
                let grade = chart_grade(chart);
                let (tag_box, score_box, grade_box) =
                    cg_chart_plate(kit, *card, chart, &tag, &score, &grade, &mut plates);
                cards.push(ChartEntry {
                    card: *card,
                    chart,
                    tag,
                    tag_box,
                    score,
                    score_box,
                    grade,
                    grade_box,
                });
            }
        }
    }
    kit.fill_rects_batch(
        &layout
            .bands
            .iter()
            .flat_map(|band| band.slots.iter().copied())
            .collect::<Vec<Rect>>(),
        hand::fade(hand::PENCIL, 0x08),
    );
    plates.draw(kit, || {
        let mut missing: Vec<Rect> = Vec::new();
        for entry in &cards {
            let cover = area(entry.card.left(), entry.card.top(), CG_CARD_W, CG_COVER_H);
            if !cover_of(kit, entry.chart, cover) {
                missing.push(cover);
            }
        }
        kit.fill_rects_batch(&missing, hand::fade(hand::PENCIL, 0x12));
    });
    let mut texts = TextBatch::new();
    for entry in &cards {
        cg_chart_text(kit, entry, &mut texts);
    }
    texts.flush(kit);
    let foot_mid = layout.foot_y + CG_FOOT_H - 6.0 * K;
    let mut left = String::from(TABLE_FOOTER_CHARTS);
    if ins.is_empty() {
        left.push_str("   ·   EMPTY");
    }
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

fn cg_tile(kit: &CanvasKit<'_>, card: Rect, song: &TableSong) {
    let cover = area(card.left(), card.top(), CG_TILE_CARD_W, CG_TILE_CARD_W);
    let seed = hand::seed_of(card.left(), card.top(), 31);
    hand::hard_shadow(kit, card, seed, CG_SHADOW, CG_SHADOW);
    let points = hand::wobble(card, seed, 1.5);
    hand::fill_shape(kit, &points, hand::PAPER);
    hand::clip_shape(kit, &points, || {
        if !cover_of_song(kit, song, cover) {
            hand::fill_shape(kit, &points, hand::fade(hand::PENCIL, 0x12));
        }
    });
    let style = hand::sans_bold(CG_CARD_TITLE_SIZE, hand::PENCIL);
    let max_w = CG_TILE_CARD_W - 2.0 * CG_TITLE_PAD;
    let title = sketch::ellipsize(kit, &style, &song.title, max_w);
    sketch::text_center(
        kit,
        &style,
        &title,
        card.left() + CG_TILE_CARD_W / 2.0,
        card.top() + CG_TILE_CARD_W + CG_PLATE_H / 2.0 + CG_CARD_TITLE_SIZE * 0.34,
        hand::PENCIL,
    );
    cg_strip(kit, card, &song.cells);
    hand::stroke_closed(kit, &points, CG_LINE, hand::PENCIL);
    hand::check(
        kit,
        area(card.right() - CG_TICK * 1.6, card.top() + 4.0 * K, CG_TICK, CG_TICK),
        CG_LINE,
        hand::fade(hand::GRASS, 0xB4),
    );
}

fn cover_of_song(kit: &CanvasKit<'_>, song: &TableSong, cover: Rect) -> bool {
    if !song.song_id.is_empty() {
        if let Some(difficulty) = song.top_difficulty() {
            let key = format!(
                "jackets/{}_{}.jpg",
                song.song_id,
                difficulty.as_str().to_lowercase()
            );
            if draw_jacket(kit, &key, cover) {
                return true;
            }
        }
    }
    draw_jacket(kit, &song.jacket_key(), cover)
}

fn cg_strip(kit: &CanvasKit<'_>, card: Rect, cells: &[TableCell]) {
    let strip = area(
        card.left(),
        card.bottom() - CG_STRIP_H,
        CG_TILE_CARD_W,
        CG_STRIP_H,
    );
    let known: Vec<TableCell> = TABLE_CELL_ORDER
        .into_iter()
        .flat_map(|difficulty| {
            cells
                .iter()
                .copied()
                .filter(move |cell| cell.known && cell.difficulty == difficulty)
        })
        .collect();
    let count = known.len();
    if count == 0 {
        return;
    }
    let width = CG_TILE_CARD_W / count as f32;
    for (index, cell) in known.iter().enumerate() {
        let cell_box = area(
            strip.left() + index as f32 * width,
            strip.top(),
            width,
            strip.height(),
        );
        let tone = hand::muted(cell.real);
        kit.fill_rect(
            Rect::from_xywh(
                cell_box.left().round(),
                cell_box.top().round(),
                cell_box.width().round().max(1.0),
                CG_STRIP_TICK.round().max(1.0),
            ),
            tone.bg,
        );
        sketch::text_center(
            kit,
            &hand::sans_bold(CG_STRIP_DIFF_SIZE, tone.bg),
            cell.real.as_str(),
            cell_box.center_x(),
            cell_box.top() + CG_STRIP_DIFF_BASE,
            tone.bg,
        );
        sketch::text_center(
            kit,
            &hand::number(CG_STRIP_CONST_SIZE, hand::PENCIL),
            &format!("{:.1}", cell.constant),
            cell_box.center_x(),
            cell_box.top() + CG_STRIP_CONST_BASE,
            hand::PENCIL,
        );
    }
}

fn paint_table_songs(kit: &CanvasKit<'_>, input: &TableInput) {
    let layout = tile_layout(input.songs.len());
    let width = TABLE_WIDTH as f32;
    let height = table_size(input).1 as f32;
    kit.fill_rect(area(0.0, 0.0, width, height), hand::PAPER);
    let mut chips = cond_chips(&input.subtitle, "ALL CHARTS");
    let charts: usize = input
        .songs
        .iter()
        .map(|song| song.known_cells().len())
        .sum();
    if charts > 0 {
        chips.push((format!("MATCHED  {charts}"), false));
    }
    if input.library > 0 {
        chips.push((format!("TOTAL  {}", input.library), false));
    }
    page_header(kit, TABLE_TITLE_TEXT, &chips, None, true);
    for (index, card) in layout.cards.iter().enumerate() {
        if let Some(song) = input.songs.get(index) {
            cg_tile(kit, *card, song);
        }
    }
    kit.fill_rects_batch(&layout.slots, hand::fade(hand::PENCIL, 0x08));
    let foot_mid = layout.foot_y + CG_FOOT_H - 6.0 * K;
    let mut left = String::from(TABLE_FOOTER_SONGS);
    if input.songs.is_empty() {
        left.push_str("   ·   EMPTY");
    }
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

pub fn table_card_pos(index: usize, top: f32) -> Rect {
    card_rect(top, 0, index)
}

pub fn table_group_height(count: usize) -> f32 {
    group_height(count)
}

use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use aurorix_render::skia_safe::{ClipOp, Rect};
use crate::cards::{CardKind, sketch};
use crate::model::{Difficulty, diff_display_weight};

pub const TABLE_WIDTH: i32 = 1409;

const CG_RAIL_W: f32 = 154.0 * K;

const CG_RAIL_GAP: f32 = 25.0 * K;

pub(super) const CG_COLS: usize = 5;

pub(super) const CG_CARD_W: f32 = 206.0 * K;

pub(super) const CG_COVER_H: f32 = 206.0 * K;

const CG_PLATE_H: f32 = 50.0 * K;

pub(super) const CG_CARD_H: f32 = 256.0 * K;

const CG_GAP_X: f32 = 25.0 * K;

pub(super) const CG_GAP_Y: f32 = 22.0 * K;

const CG_PITCH_X: f32 = CG_CARD_W + CG_GAP_X;

const CG_PITCH_Y: f32 = CG_CARD_H + CG_GAP_Y;

const CG_GROUP_GAP: f32 = 28.0 * K;

pub(super) const CG_COL_X0: f32 = CG_LEFT + CG_RAIL_W + CG_RAIL_GAP;

pub(super) const CG_RIGHT: f32 = CG_COL_X0 + CG_COLS as f32 * CG_CARD_W + (CG_COLS as f32 - 1.0) * CG_GAP_X;

const CG_TILE_COLS: usize = CG_COLS;

pub(super) const CG_TILE_CARD_W: f32 =
    ((CG_RIGHT - CG_LEFT - (CG_COLS as f32 - 1.0) * CG_GAP_X) / CG_COLS as f32) as i32 as f32;

pub(super) const CG_STRIP_H: f32 = 34.0 * K;

pub(super) const CG_TILE_H: f32 = CG_TILE_CARD_W + CG_PLATE_H + CG_STRIP_H;

const CG_TILE_PITCH_X: f32 = CG_TILE_CARD_W + CG_GAP_X;

pub(super) const CG_TILE_PITCH_Y: f32 = CG_TILE_H + CG_GAP_Y;

const CG_STRIP_DIFF_SIZE: f32 = 11.0 * K;

const CG_STRIP_CONST_SIZE: f32 = 15.0 * K;

const CG_STRIP_TICK: f32 = 3.0 * K;

const CG_STRIP_DIFF_BASE: f32 = 14.0 * K;

const CG_STRIP_CONST_BASE: f32 = 30.0 * K;

pub(super) const CG_LOGO_H: f32 = 78.0 * K;

pub(super) const CG_LOGO_RIGHT: f32 = CG_RIGHT - 46.0 * K;

pub(super) const CG_LOGO_TOP: f32 = 76.0 * K;

const CG_LOGO_MARK_X: f32 = 267.0;

const CG_LOGO_MARK_Y: f32 = 25.0;

const CG_LOGO_MARK_W: f32 = 995.0;

const CG_LOGO_MARK_H: f32 = 227.0;

const CG_TITLE_X: f32 = CG_HEAD_X0 + 56.0 * K;

const CG_CHIP_GAP: f32 = 9.0 * K;

pub(super) const CG_CHIP_X0: f32 = CG_TITLE_X;

const CG_TITLE_PAD: f32 = 17.0 * K;

const CG_CARD_TITLE_SIZE: f32 = 18.0 * K;

const CG_CARD_TITLE_W: f32 = CG_CARD_W - 2.0 * CG_TITLE_PAD;

pub(super) const CG_TICK: f32 = 12.0 * K;

const CG_SHADOW: f32 = 5.0 * K;

pub(super) const CG_LINE: f32 = 2.0 * K;

const CG_HEAD_TITLE_SIZE: f32 = 46.0 * K;

const CG_HEAD_TITLE_BASE: f32 = 104.0 * K;

const CG_CHIP_TOP: f32 = 124.0 * K;

const CG_CHIP_H: f32 = 32.0 * K;

const CG_CHIP_SIZE: f32 = 16.0 * K;

const CG_CHIP_PAD_X: f32 = 14.0 * K;

const TABLE_TITLE_TEXT: &str = "CHART CONSTANTS";

pub(super) const TABLE_FOOTER_CHARTS: &str = "VIEW  CHARTS  //  BANDED BY CONSTANT";

pub(super) const TABLE_FOOTER_SONGS: &str = "VIEW  SONGS  //  SORTED BY MAX CONSTANT";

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

fn table_chips(kit: &CanvasKit<'_>, origin_x: f32, origin_y: f32, texts: &[(String, bool)]) {
    let mut x = CG_CHIP_X0 - origin_x;
    let y = CG_CHIP_TOP - origin_y;
    for (text, dark) in texts {
        let ink = if *dark { hand::PAPER } else { hand::PENCIL };
        let style = hand::hand(CG_CHIP_SIZE, ink);
        let width = sketch::text_width(kit, &style, text) + 2.0 * CG_CHIP_PAD_X;
        let box_ = area(x, y, width, CG_CHIP_H);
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
            box_.left() + CG_CHIP_PAD_X,
            box_.top() + CG_CHIP_H / 2.0 + CG_CHIP_SIZE * 0.36,
            ink,
        );
        x += width + CG_CHIP_GAP;
    }
}

fn cg_header(kit: &CanvasKit<'_>, chips: &[(String, bool)]) {
    let box_ = area(CG_HEAD_X0, CG_HEAD_T, CG_RIGHT - CG_HEAD_X0, CG_TALL);
    let seed = hand::seed_of(box_.left(), box_.top(), 5);
    let title = hand::hand(CG_HEAD_TITLE_SIZE, hand::PENCIL);
    let width = sketch::text_width(kit, &title, TABLE_TITLE_TEXT);
    let swipe = area(
        CG_TITLE_X - 6.0 * K,
        CG_HEAD_TITLE_BASE - CG_HEAD_TITLE_SIZE * 0.34,
        width + 12.0 * K,
        CG_HEAD_TITLE_SIZE * 0.48,
    );
    hand::dash_box(
        kit,
        box_,
        seed,
        2.6,
        CG_LINE * 1.1,
        10.0 * K,
        8.0 * K,
        hand::fade(hand::PENCIL, 0xB4),
    );
    hand::swipe(kit, swipe, seed ^ 0x11, hand::fade(hand::AMBER, 0x42));
    sketch::text(
        kit,
        &title,
        TABLE_TITLE_TEXT,
        CG_TITLE_X,
        CG_HEAD_TITLE_BASE,
        hand::PENCIL,
    );
    let under = hand::wave_points(
        CG_TITLE_X,
        CG_TITLE_X + width * 1.03,
        CG_HEAD_TITLE_BASE + 10.0 * K,
        1.9 * K,
        seed ^ 0x22,
    );
    hand::stroke_shape(kit, &under, CG_LINE * 1.2, hand::VERMILION);
    let spine_x = box_.left() + 26.0 * K;
    let spine = [
        (spine_x + 1.8, box_.top() + 28.0 * K),
        (spine_x - 1.4, box_.center_y()),
        (spine_x + 1.2, box_.bottom() - 28.0 * K),
    ];
    hand::stroke_shape(kit, &spine, 4.6 * K, hand::VERMILION);
    table_chips(kit, 0.0, 0.0, chips);
    cg_logo(kit);
}

fn cg_logo(kit: &CanvasKit<'_>) {
    let key = "logo/arcaea_logo.png";
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some((iw, ih)) = texture.dimensions() else {
        return;
    };
    if iw <= 0 || ih <= 0 {
        return;
    }
    let Some(image) = texture.image() else {
        return;
    };
    let k = CG_LOGO_H / CG_LOGO_MARK_H;
    let ink_w = CG_LOGO_MARK_W * k;
    let x = CG_LOGO_RIGHT - ink_w;
    let ox = x - CG_LOGO_MARK_X * k;
    let oy = CG_LOGO_TOP - CG_LOGO_MARK_Y * k;
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(area(x, CG_LOGO_TOP, ink_w, CG_LOGO_H), ClipOp::Intersect, true);
    let _ = kit.image_rect(
        image,
        area(ox, oy, iw as f32 * k, ih as f32 * k),
    );
    canvas.restore();
}

fn cover_of(
    kit: &CanvasKit<'_>,
    song_id: &str,
    difficulty: Option<Difficulty>,
    fallback: &str,
    cover: Rect,
) -> bool {
    if !song_id.is_empty() {
        if let Some(difficulty) = difficulty {
            let key = format!(
                "jackets/{song_id}_{}.jpg",
                difficulty.as_str().to_lowercase()
            );
            if kit.draw_asset_cover(&key, cover, 0.0).is_ok() {
                return true;
            }
        }
    }
    kit.draw_asset_cover(fallback, cover, 0.0).is_ok()
}

fn cg_card(kit: &CanvasKit<'_>, card: Rect, chart: &TableChart) {
    let tone = hand::muted(chart.difficulty);
    let seed = hand::seed_of(card.left(), card.top(), 29);
    let points = hand::wobble(card, seed, 1.5);
    deco::card_base(kit, card, seed, hand::PAPER, "paper", CG_SHADOW, |pen, local| {
        let rule = hand::wave_points(
            local.left() + CG_TITLE_PAD,
            local.right() - CG_TITLE_PAD,
            local.top() + CG_COVER_H + CG_PLATE_H * 0.82,
            1.2 * K,
            seed ^ 0x66,
        );
        hand::stroke_shape(pen, &rule, 1.4 * K, hand::fade(hand::LAKE, 0xB4));
    });
    let cover = area(card.left(), card.top(), CG_CARD_W, CG_COVER_H);
    hand::clip_shape(kit, &points, || {
        if !cover_of(
            kit,
            &chart.song_id,
            Some(chart.difficulty),
            &chart.jacket_key(),
            cover,
        ) {
            hand::fill_shape(kit, &points, hand::fade(hand::PENCIL, 0x12));
        }
    });
    let tag_text = if chart.has_constant && chart.constant > 0.0 {
        format!("{} {:.1}", chart.difficulty.as_str(), chart.constant)
    } else {
        chart.difficulty.as_str().to_string()
    };
    cg_card_tag(kit, card, &tag_text, tone, 1.0);
    let plate_top = card.top() + CG_COVER_H;
    let style = hand::serif_bold(CG_CARD_TITLE_SIZE, hand::PENCIL);
    let title = sketch::ellipsize(kit, &style, &chart.title, CG_CARD_TITLE_W);
    sketch::text_center(
        kit,
        &style,
        &title,
        card.left() + CG_CARD_W / 2.0,
        plate_top + CG_PLATE_H / 2.0 + CG_CARD_TITLE_SIZE * 0.34,
        hand::PENCIL,
    );
    hand::stroke_closed(kit, &points, CG_LINE, hand::PENCIL);
    deco::corner(kit, card, CG_TICK, seed, hand::fade(tone.bg, 0xE0));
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
    cg_header(kit, &chips);
    let groups = table_groups(input);
    let mut flat: Vec<&TableChart> = Vec::new();
    for (_, charts) in &groups {
        flat.extend(charts.iter().copied());
    }
    for band in &layout.bands {
        let from = band.seq.min(flat.len());
        let merged = band.top_label != band.bot_label;
        cg_rail(kit, band, &band.top_label, &band.bot_label, merged, 1.0);
        for (index, card) in band.cards.iter().enumerate() {
            if let Some(chart) = flat.get(from + index) {
                cg_card(kit, *card, chart);
            }
        }
        for slot in &band.slots {
            cg_locked(kit, *slot);
        }
    }
    let foot_mid = layout.foot_y + CG_FOOT_H - 6.0 * K;
    let mut left = String::from(TABLE_FOOTER_CHARTS);
    if ins.is_empty() {
        left.push_str("   ·   EMPTY");
    }
    sketch::text(
        kit,
        &hand::serif(CG_FOOT_SIZE, hand::fade(hand::PENCIL, 0x70)),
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
        if !cover_of(
            kit,
            &song.song_id,
            song.top_difficulty(),
            &song.jacket_key(),
            cover,
        ) {
            hand::fill_shape(kit, &points, hand::fade(hand::PENCIL, 0x12));
        }
    });
    let style = hand::serif_bold(CG_CARD_TITLE_SIZE, hand::PENCIL);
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
            area(
                cell_box.left(),
                cell_box.top(),
                cell_box.width(),
                CG_STRIP_TICK,
            ),
            tone.bg,
        );
        sketch::text_center(
            kit,
            &hand::hand(CG_STRIP_DIFF_SIZE, tone.bg),
            cell.real.as_str(),
            cell_box.center_x(),
            cell_box.top() + CG_STRIP_DIFF_BASE,
            tone.bg,
        );
        sketch::text_center(
            kit,
            &hand::serif_bold(CG_STRIP_CONST_SIZE, hand::PENCIL),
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
    cg_header(kit, &chips);
    for (index, card) in layout.cards.iter().enumerate() {
        if let Some(song) = input.songs.get(index) {
            cg_tile(kit, *card, song);
        }
    }
    for slot in &layout.slots {
        cg_locked(kit, *slot);
    }
    let foot_mid = layout.foot_y + CG_FOOT_H - 6.0 * K;
    let mut left = String::from(TABLE_FOOTER_SONGS);
    if input.songs.is_empty() {
        left.push_str("   ·   EMPTY");
    }
    sketch::text(
        kit,
        &hand::serif(CG_FOOT_SIZE, hand::fade(hand::PENCIL, 0x70)),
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

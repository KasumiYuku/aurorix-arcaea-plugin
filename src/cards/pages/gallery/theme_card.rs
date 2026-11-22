use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::CanvasKit;
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};

pub const THEME_WIDTH: i32 = 2016;

const THEME_COLS: usize = 5;

const THEME_TILE_GAP: f32 = 18.0;

const THEME_SECTION_H: f32 = 58.0;

const THEME_SECTION_GAP: f32 = 48.0;

const THEME_LABEL_GAP: f32 = 72.0;

const THEME_ROW_GAP: f32 = 30.0;

const THEME_BADGE: f32 = 52.0;

fn tile_w() -> f32 {
    let content = PICK_BASE_W - 2.0 * PICK_MARGIN_X;
    let gaps = THEME_TILE_GAP * (THEME_COLS - 1) as f32;
    pt((content - gaps) / THEME_COLS as f32)
}

fn thumb_h(aspect: f32) -> f32 {
    (tile_w() / aspect.max(0.2)).round()
}

fn row_count(entries: usize) -> usize {
    entries.div_ceil(THEME_COLS)
}

fn row_height(aspect: f32) -> f32 {
    thumb_h(aspect) + pt(THEME_LABEL_GAP) + pt(THEME_ROW_GAP)
}

fn section_height(section: &ThemeSection) -> f32 {
    pt(THEME_SECTION_H) + row_count(section.entries.len()) as f32 * row_height(section.aspect)
}

pub fn theme_size(input: &ThemeInput) -> (i32, i32) {
    let mut height = pt(PICK_GRID_TOP);
    let last = input.sections.len().saturating_sub(1);
    for (index, section) in input.sections.iter().enumerate() {
        height += section_height(section);
        if index < last {
            height += pt(THEME_SECTION_GAP);
        }
    }
    height += pt(PICK_FOOTER_H);
    (
        THEME_WIDTH,
        (height.round() as i32).clamp(MIN_HEIGHT, MAX_HEIGHT),
    )
}

pub fn theme_request(input: &ThemeInput) -> RenderRequest {
    let (width, height) = theme_size(input);
    request_for(width, height)
}

pub fn theme_card(input: ThemeInput) -> RenderCard {
    let request = theme_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Theme.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("theme", &input);
    RenderCard::new(request, label, move |kit| paint_theme(kit, &input)).with_cache_key(cache_key)
}

fn badge(kit: &CanvasKit<'_>, x: f32, y: f32, number: i32) {
    if number < 0 {
        return;
    }
    let side = pt(THEME_BADGE);
    kit.rrect_fill(
        Rect::from_xywh(x, y, side, side),
        side * 0.28,
        PICK_TEXT_MAIN,
    );
    let style =
        TextStyle::new(theme::FONT_TITLE, font_wall(side * 0.34)).with_color(PICK_PLATE);
    sketch::text_center(
        kit,
        &style,
        number.to_string().as_str(),
        x + side / 2.0,
        y + side / 2.0 + side * 0.17,
        PICK_PLATE,
    );
}

fn active_tag(kit: &CanvasKit<'_>, right: f32, center_y: f32) {
    let style = wall_text(22.0 * 0.93, PICK_PLATE);
    let width = sketch::text_width(kit, &style, "当前");
    let pad = pt(14.0);
    let height = pt(34.0);
    let x0 = right - width - 2.0 * pad;
    kit.rrect_fill(
        Rect::from_xywh(x0, center_y - height / 2.0, right - x0, height),
        height / 2.0,
        PICK_TEXT_MAIN,
    );
    sketch::text_center(
        kit,
        &style,
        "当前",
        (x0 + right) / 2.0,
        center_y + style.size as f32 * 0.36,
        PICK_PLATE,
    );
}

fn tile(kit: &CanvasKit<'_>, x: f32, y: f32, height: f32, entry: &ThemeEntry) {
    let width = tile_w();
    let radius = pt(12.0);
    let thumb = Rect::from_xywh(x, y, width, height);
    match entry.preview.as_deref() {
        Some(key) if !key.is_empty() => {
            sketch::paste_stretch_round(kit, key, thumb, radius, PICK_CHIP);
        }
        _ => {
            kit.rrect_fill(thumb, radius, PICK_CHIP);
        }
    }
    let inset = pt(10.0);
    badge(kit, x + inset, y + inset, entry.number);
    if entry.active {
        active_tag(kit, x + width - inset, y + height - inset - pt(17.0));
    }
    let name_style = wall_text(30.0, PICK_TEXT_MAIN);
    let name = sketch::ellipsize(kit, &name_style, entry.label.as_str(), width);
    sketch::text(
        kit,
        &name_style,
        name.as_str(),
        x,
        y + height + pt(THEME_LABEL_GAP),
        PICK_TEXT_MAIN,
    );
}

fn section_head(kit: &CanvasKit<'_>, left: f32, right: f32, y: f32, section: &ThemeSection) {
    if section.label.is_empty() {
        return;
    }
    let style = wall_text(30.0, PICK_TEXT_MAIN);
    let base = y + pt(36.0);
    sketch::text(
        kit,
        &style,
        section.label.as_str(),
        left,
        base,
        PICK_TEXT_MAIN,
    );
    let count = format!("{} 款", section.entries.len());
    let dim = wall_text(22.0 * 0.93, PICK_TEXT_DIM);
    sketch::text_right(kit, &dim, count.as_str(), right, base, PICK_TEXT_DIM);
    kit.fill_rect(
        Rect::from_xywh(left, y + pt(48.0), right - left, pt(2.0).max(1.0)),
        PICK_RULE,
    );
}

pub fn paint_theme(kit: &CanvasKit<'_>, input: &ThemeInput) {
    let (width, height) = theme_size(input);
    let width = width as f32;
    let height = height as f32;
    pick_ground(kit, width, height);
    pick_head(kit, width, &input.title, &input.subtitle, &input.hint);
    let left = pt(PICK_MARGIN_X);
    let right = width - left;
    let mut y = pt(PICK_GRID_TOP);
    let last = input.sections.len().saturating_sub(1);
    for (index, section) in input.sections.iter().enumerate() {
        section_head(kit, left, right, y, section);
        y += pt(THEME_SECTION_H);
        let thumb = thumb_h(section.aspect);
        for (slot, entry) in section.entries.iter().enumerate() {
            let column = slot % THEME_COLS;
            let line = slot / THEME_COLS;
            let x = left + column as f32 * (tile_w() + pt(THEME_TILE_GAP));
            tile(kit, x, y + line as f32 * row_height(section.aspect), thumb, entry);
        }
        y += row_count(section.entries.len()) as f32 * row_height(section.aspect);
        if index < last {
            y += pt(THEME_SECTION_GAP);
        }
    }
    pick_footer(kit, width, height, &input.note);
}

use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use crate::cards::CardKind;

pub const CHAR_WIDTH: i32 = 2016;

pub(super) const PICK_SQUARE: PickWall = PickWall {
    cols: 8,
    aspect: 1.0,
    inner: 0.8,
};

pub fn char_size(input: &CharInput) -> (i32, i32) {
    let (_, height) = PICK_SQUARE.canvas(input.cells.len());
    (CHAR_WIDTH, height.clamp(MIN_HEIGHT, MAX_HEIGHT))
}

pub fn char_request(input: &CharInput) -> RenderRequest {
    let (width, height) = char_size(input);
    request_for(width, height)
}

pub fn char_card(input: CharInput) -> RenderCard {
    let request = char_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Char.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("char", &input);
    RenderCard::new(request, label, move |kit| paint_char(kit, &input)).with_cache_key(cache_key)
}

pub fn paint_char(kit: &CanvasKit<'_>, input: &CharInput) {
    let cells: Vec<(String, i32)> = input
        .cells
        .iter()
        .enumerate()
        .map(|(index, cell)| (cell.image_key(), index as i32 + 1))
        .collect();
    paint_wall(
        kit,
        PICK_SQUARE,
        &input.title,
        &input.subtitle,
        &input.group_text(),
        &input.note,
        &cells,
    );
}

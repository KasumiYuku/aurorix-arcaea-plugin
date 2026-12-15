use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use crate::cards::CardKind;

pub const BANNER_WIDTH: i32 = 2016;

pub(super) const PICK_WIDE: PickWall = PickWall {
    cols: 3,
    aspect: 4.2,
    inner: 0.94,
};

pub fn banner_size(input: &BannerInput) -> (i32, i32) {
    let (_, height) = PICK_WIDE.canvas(input.cells.len());
    (BANNER_WIDTH, height.clamp(MIN_HEIGHT, MAX_HEIGHT))
}

pub fn banner_request(input: &BannerInput) -> RenderRequest {
    let (width, height) = banner_size(input);
    request_for(width, height)
}

pub fn banner_card(input: BannerInput) -> RenderCard {
    let request = banner_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Banner.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("banner", &input);
    RenderCard::new(request, label, move |kit| paint_banner(kit, &input)).with_cache_key(cache_key)
}

pub fn paint_banner(kit: &CanvasKit<'_>, input: &BannerInput) {
    let cells: Vec<(String, i32)> = input
        .cells
        .iter()
        .enumerate()
        .map(|(index, cell)| (cell.key.clone(), index as i32 + 1))
        .collect();
    paint_wall(
        kit,
        PICK_WIDE,
        &input.title,
        &input.subtitle,
        &input.group_text(),
        &input.note,
        &cells,
    );
}

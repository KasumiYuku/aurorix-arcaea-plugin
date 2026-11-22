use aurorix_render::CanvasKit;

use super::{area, BG, BG_ALT, BG_DEEP, H, W};

const CELL: f32 = 32.0;

pub(crate) fn paint(kit: &CanvasKit<'_>) {
    kit.fill_rect(area(0.0, 0.0, W, H), BG_DEEP);
    let columns = (W / CELL).ceil() as usize;
    let rows = (H / CELL).ceil() as usize;
    let mut deep = Vec::with_capacity(columns * rows / 2);
    let mut base = Vec::with_capacity(columns * rows / 2);
    let mut light = Vec::with_capacity(columns * rows / 4);
    for row in 0..rows {
        for column in 0..columns {
            let cell = area(column as f32 * CELL, row as f32 * CELL, CELL, CELL);
            let shade = tone(column, row, rows);
            match shade {
                0 => deep.push(cell),
                1 => base.push(cell),
                _ => light.push(cell),
            }
        }
    }
    kit.fill_rects_batch(&deep, BG_DEEP);
    kit.fill_rects_batch(&base, BG);
    kit.fill_rects_batch(&light, BG_ALT);
}

fn tone(column: usize, row: usize, rows: usize) -> usize {
    let weight = ((row * 100) / rows.max(1) + (column * 37) % 11) % 100;
    match weight {
        0..=54 => 1,
        55..=88 => 0,
        _ => 2,
    }
}

use super::*;

use std::sync::{Mutex, OnceLock};

use aurorix_render::skia_safe::{surfaces, AlphaType, ColorType, Image, ImageInfo};

use crate::cards::memo::{self, Memo};
use crate::cards::theme::Theme;

use super::body::draw_potential_row;

fn pixel_at(data: &[u8], width: i32, x: i32, y: i32) -> [u8; 4] {
    let index = ((y as usize) * (width as usize) + x as usize) * 4;
    [
        data[index],
        data[index + 1],
        data[index + 2],
        data[index + 3],
    ]
}

fn mix8(from: u8, to: u8, t: f32) -> u8 {
    (from as f32 + (to as f32 - from as f32) * t + 0.5) as u8
}

static SECTION_MEMO: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

fn blank_section_label(theme: Theme, image: &Image) -> Option<Image> {
    let key = format!(
        "section|{}|{}x{}",
        theme.name,
        image.width(),
        image.height()
    );
    memo::cached(&SECTION_MEMO, key.as_str(), || {
        let built = blank_section_raw(theme, image)?;
        let bytes = (built.width() as usize) * (built.height() as usize) * 4;
        Some((built, bytes))
    })
}

fn blank_section_raw(theme: Theme, image: &Image) -> Option<Image> {
    let width = image.width();
    let height = image.height();
    if width <= 0 || height <= 0 {
        return None;
    }
    let (x0, x1, y0, y1) = panel_ink(theme.clone());
    let bx0 = x0 as i32;
    let bx1 = x1 as i32;
    let by0 = y0 as i32;
    let by1 = y1 as i32;
    let span = by1 - by0;
    if span <= 0 || bx1 <= bx0 || bx0 < 1 || bx1 >= width {
        return None;
    }
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let row_bytes = width as usize * 4;
    let mut data = vec![0u8; row_bytes * height as usize];
    let hint = aurorix_render::skia_safe::image::CachingHint::Allow;
    if !image.read_pixels(&info, &mut data, row_bytes, (0, 0), hint) {
        return None;
    }
    if theme.score.panel.has_custom_ink() {
        if by0 < 1 || by1 >= height {
            return None;
        }
        let count = (bx1 - bx0) as usize;
        let mut top = vec![[0u8; 4]; count];
        let mut bot = vec![[0u8; 4]; count];
        for (index, slot) in top.iter_mut().enumerate() {
            *slot = pixel_at(&data, width, bx0 + index as i32, by0 - 1);
        }
        for (index, slot) in bot.iter_mut().enumerate() {
            *slot = pixel_at(&data, width, bx0 + index as i32, by1);
        }
        for y in by0..by1 {
            let t = (y - by0 + 1) as f32 / (span + 1) as f32;
            for index in 0..count {
                let x = bx0 + index as i32;
                let offset = ((y as usize) * (width as usize) + x as usize) * 4;
                for channel in 0..4 {
                    data[offset + channel] = mix8(top[index][channel], bot[index][channel], t);
                }
            }
        }
    } else {
        let mut left = vec![[0u8; 4]; span as usize];
        let mut right = vec![[0u8; 4]; span as usize];
        for (index, slot) in left.iter_mut().enumerate() {
            *slot = pixel_at(&data, width, bx0 - 1, by0 + index as i32);
        }
        for (index, slot) in right.iter_mut().enumerate() {
            *slot = pixel_at(&data, width, bx1, by0 + index as i32);
        }
        for y in by0..by1 {
            let row = (y - by0) as usize;
            for x in bx0..bx1 {
                let t = (x - bx0) as f32 / (bx1 - bx0) as f32;
                let offset = ((y as usize) * (width as usize) + x as usize) * 4;
                for channel in 0..4 {
                    data[offset + channel] = mix8(left[row][channel], right[row][channel], t);
                }
            }
        }
    }
    let bytes = aurorix_render::skia_safe::Data::new_copy(&data);
    aurorix_render::skia_safe::images::raster_from_data(&info, bytes, row_bytes)
}

static FACE_BASE_MEMO: OnceLock<Mutex<Memo<(Image, u32, u32)>>> = OnceLock::new();

pub(super) fn draw_face_base(kit: &CanvasKit<'_>, theme: Theme) {
    let full = ltrb(0.0, 0.0, CARD_WIDTH as f32, dr(SCORE_VIEW_H));
    if let Some(image) = face_base(kit, theme.clone()) {
        kit.image_rect(&image, full);
        return;
    }
    draw_result_backdrop(kit, theme.clone());
    draw_result_banner(kit, theme);
}

fn face_base(kit: &CanvasKit<'_>, theme: Theme) -> Option<Image> {
    let key = format!("face-base|{}", theme.name);
    let built = memo::cached(&FACE_BASE_MEMO, &key, || {
        let width = CARD_WIDTH;
        let height = dr(SCORE_VIEW_H).round() as i32;
        if width <= 0 || height <= 0 {
            return None;
        }
        let info = ImageInfo::new_n32_premul((width, height), None);
        let mut surface = surfaces::raster(&info, None, None)?;
        surface
            .canvas()
            .clear(aurorix_render::skia_safe::Color::TRANSPARENT);
        let inner = CanvasKit::new(surface.canvas(), kit.context());
        draw_result_backdrop(&inner, theme.clone());
        draw_result_banner(&inner, theme);
        let image = surface.image_snapshot();
        let bytes = (width as usize) * (height as usize) * 4;
        Some(((image, width as u32, height as u32), bytes))
    })?;
    Some(built.0)
}

fn draw_result_backdrop(kit: &CanvasKit<'_>, theme: Theme) {
    let full = ltrb(0.0, 0.0, CARD_WIDTH as f32, dr(SCORE_VIEW_H));
    let Some(image) = backdrop_image(kit, theme) else {
        kit.fill_rect(full, BACKDROP_FALLBACK);
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 {
        kit.fill_rect(full, BACKDROP_FALLBACK);
        return;
    }
    let height = full.width() as f64 * ih / iw;
    blit(
        kit,
        &image,
        None,
        ltrb(0.0, 0.0, full.right(), height as f32),
        255,
    );
}

fn draw_result_banner(kit: &CanvasKit<'_>, theme: Theme) {
    let Some(image) = themed_image(kit, theme.clone(), "panel/banner.png") else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let width = 1920.0 * 0.667;
    let x = TITLE_CX - width / 2.0;
    let dark_src = ltrb(0.0, 0.0, 1920.0, 190.0);
    let dark_dst = crect(
        x,
        VIEW_MID - CARD_TOP_ROW,
        width,
        DARK_BOT_ROW - CARD_TOP_ROW,
    );
    paste_feathered(kit, &image, dark_src, dark_dst, 0.0, 0.0);
    let white_src = ltrb(0.0, 190.0, 1920.0, 944.0);
    let white_dst = crect(
        x,
        VIEW_MID - DARK_BOT_ROW,
        width,
        CARD_BOT_ROW - DARK_BOT_ROW,
    );
    paste_feathered(kit, &image, white_src, white_dst, 0.0, dr(8.0));
}

pub(super) fn draw_result_section(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let theme = input.theme.clone();
    let Some(image) = themed_image(kit, theme.clone(), "panel/section_high.png") else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let blanked = blank_section_label(theme.clone(), &image);
    let image = blanked.unwrap_or(image);
    let dst = crect(437.86, 469.12, 691.0 * 0.66, 394.0 * 0.66);
    let src = ltrb(0.0, 0.0, iw as f32, ih as f32);
    paste_feathered(kit, &image, src, dst, dr(10.0), dr(10.0));
    draw_potential_row(kit, input, panel_word_dx(theme.clone()));
}

pub(super) fn panel_ink(theme: Theme) -> (f64, f64, f64, f64) {
    theme.score.panel.ink()
}

pub(super) fn panel_word_dx(theme: Theme) -> f64 {
    theme.score.panel.word_dx()
}

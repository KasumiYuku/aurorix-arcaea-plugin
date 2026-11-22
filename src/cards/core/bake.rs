use std::sync::{Mutex, OnceLock};

use aurorix_render::skia_safe::{surfaces, Color, Image, ImageInfo, Rect};
use aurorix_render::CanvasKit;

use crate::cards::memo::{self, Memo};
use crate::cards::theme;

pub fn zoom(kit: &CanvasKit<'_>) -> f32 {
    kit.canvas()
        .local_to_device_as_3x3()
        .scale_x()
        .abs()
        .clamp(0.5, 4.0)
}

pub fn raster<F>(kit: &CanvasKit<'_>, width: i32, height: i32, zoom: f32, draw: F) -> Option<Image>
where
    F: FnOnce(&CanvasKit<'_>),
{
    if width <= 0 || height <= 0 {
        return None;
    }
    let info = ImageInfo::new_n32_premul((width, height), None);
    let mut surface = surfaces::raster(&info, None, None)?;
    surface.canvas().clear(Color::TRANSPARENT);
    surface.canvas().scale((zoom, zoom));
    let inner = CanvasKit::with_chain(surface.canvas(), kit.context(), theme::chain());
    draw(&inner);
    Some(surface.image_snapshot())
}

pub fn sheet<F>(
    kit: &CanvasKit<'_>,
    cell: &'static OnceLock<Mutex<Memo<Image>>>,
    tag: &str,
    width: f32,
    height: f32,
    draw: F,
) -> Option<Image>
where
    F: FnOnce(&CanvasKit<'_>),
{
    let zoom = zoom(kit);
    let device_w = (width * zoom).round() as i32;
    let device_h = (height * zoom).round() as i32;
    if device_w <= 0 || device_h <= 0 {
        return None;
    }
    let key = format!("{tag}|{device_w}x{device_h}");
    memo::cached(cell, key.as_str(), || {
        let image = raster(kit, device_w, device_h, zoom, draw)?;
        Some((image, device_w as usize * device_h as usize * 4))
    })
}

pub fn paste(kit: &CanvasKit<'_>, image: &Image, area: Rect) {
    kit.image_rect_with_sampling(image, area, aurorix_render::kit::sampling_nearest());
}


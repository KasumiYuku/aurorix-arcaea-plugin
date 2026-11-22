use aurorix_render::skia_safe::{Image, Rect};
use aurorix_render::{CanvasKit, Color};

use super::skin::B50Theme;
use super::{card, rect, skin, sx, RS};

pub const CARD_BASE: &str = "b50/card-base.png";

pub const HEADER_BAND: &str = "b50/header-band.png";

pub fn band_stops() -> [(f32, Color); 3] {
    [
        (0.0, Color::new(0xFF, 0xFF, 0xFF, 0x62)),
        (0.5, Color::new(0xFF, 0xFF, 0xFF, 0x38)),
        (1.0, Color::new(0xFF, 0xFF, 0xFF, 0x00)),
    ]
}

pub fn margin(t: &B50Theme) -> f32 {
    let far = &t.card.shadow;
    let near = &t.card.shadow_near;
    let sigma = far.sigma.max(near.sigma) * RS;
    let dy = far.dy.abs().max(near.dy.abs()) * RS;
    (4.0 * sigma + dy).ceil().max(1.0)
}

pub fn base_size(t: &B50Theme) -> (i32, i32) {
    let m = margin(t) as i32;
    (sx(t.grid.cw) as i32 + m * 2, sx(t.grid.ch) as i32 + m * 2)
}

pub fn base_rect(t: &B50Theme, x: f32, y: f32) -> Rect {
    let m = margin(t);
    rect(
        x - m,
        y - m,
        sx(t.grid.cw) + m * 2.0,
        sx(t.grid.ch) + m * 2.0,
    )
}

pub fn card_base(kit: &CanvasKit<'_>) -> Image {
    let t = skin();
    let (width, height) = base_size(&t);
    texture(kit, CARD_BASE, width, height)
}

pub fn band_size(t: &B50Theme) -> (i32, i32) {
    ((t.canvas.width * RS) as i32, sx(t.header.band_h) as i32)
}

pub fn header_band(kit: &CanvasKit<'_>) -> Image {
    let (width, height) = band_size(&skin());
    texture(kit, HEADER_BAND, width, height)
}

fn texture(kit: &CanvasKit<'_>, key: &str, width: i32, height: i32) -> Image {
    let image = kit
        .asset(key)
        .unwrap_or_else(|error| panic!("{key} 必须存在: {error}"))
        .image()
        .cloned()
        .unwrap_or_else(|| panic!("{key} 必须可解码"));
    assert_eq!(
        (image.width(), image.height()),
        (width, height),
        "{key} 的尺寸必须与当前 B50 皮肤一致"
    );
    image
}

pub fn paint_card_base(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    card::paint_card_base(kit, t, area);
}

pub fn paint_header_band(kit: &CanvasKit<'_>, width: f32, height: f32) {
    super::fill_vertical(kit, rect(0.0, 0.0, width, height), &band_stops());
}

#[cfg(test)]
mod tests {
    use aurorix_render::skia_safe::{surfaces, AlphaType, ColorType, ImageInfo};

    use super::*;
    use crate::cards::harness;
    use crate::cards::theme;

    fn surface(width: i32, height: i32) -> aurorix_render::skia_safe::Surface {
        surfaces::raster_n32_premul((width, height)).expect("烘焙表面")
    }

    fn pixels(surface: &mut aurorix_render::skia_safe::Surface) -> Vec<u8> {
        let (width, height) = (surface.width(), surface.height());
        let info = ImageInfo::new((width, height), ColorType::RGBA8888, AlphaType::Premul, None);
        let row = width as usize * 4;
        let mut data = vec![0u8; row * height as usize];
        assert!(surface.read_pixels(&info, &mut data, row, (0, 0)));
        data
    }

    fn kit_image(harness: &harness::Harness, key: &str) -> Option<Image> {
        let mut scratch = surface(1, 1);
        let kit = CanvasKit::with_chain(scratch.canvas(), harness.context(), theme::chain());
        kit.asset(key).ok()?.image().cloned()
    }

    fn write_png(surface: &mut aurorix_render::skia_safe::Surface, path: std::path::PathBuf) {
        let pixmap = surface.peek_pixels().expect("读取像素");
        let bytes = aurorix_render::skia_safe::encode::pixmap(
            &pixmap,
            aurorix_render::skia_safe::EncodedImageFormat::PNG,
            None,
        )
        .expect("编码 PNG");
        std::fs::write(path, bytes).expect("写贴图");
    }

    fn baked_base() -> Vec<u8> {
        let harness = harness::Harness::new();
        let t = B50Theme::official();
        let (width, height) = base_size(t);
        let mut canvas = surface(width, height);
        {
            let canvas = canvas.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            canvas.translate((margin(t), margin(t)));
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            paint_card_base(&kit, t, rect(0.0, 0.0, sx(t.grid.cw), sx(t.grid.ch)));
        }
        pixels(&mut canvas)
    }

    #[test]
    #[ignore = "离线烘焙 classic B50 贴图"]
    fn case_bake_writes_assets() {
        let harness = harness::Harness::new();
        let t = B50Theme::official();
        let dir = crate::assets_root().join("b50");
        std::fs::create_dir_all(dir.as_path()).expect("建贴图目录");
        let (width, height) = base_size(t);
        let mut base = surface(width, height);
        {
            let canvas = base.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            canvas.translate((margin(t), margin(t)));
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            paint_card_base(&kit, t, rect(0.0, 0.0, sx(t.grid.cw), sx(t.grid.ch)));
        }
        write_png(&mut base, dir.join("card-base.png"));

        let (band_w, band_h) = band_size(t);
        let mut band = surface(band_w, band_h);
        {
            let canvas = band.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            paint_header_band(&kit, band_w as f32, band_h as f32);
        }
        write_png(&mut band, dir.join("header-band.png"));
        println!("烘焙完成 {}x{} / {}x{}", width, height, band_w, band_h);
    }

    #[test]
    fn case_610_baked_card_base_matches_paint() {
        let harness = harness::Harness::new();
        let t = B50Theme::official();
        let (width, height) = base_size(t);
        let Some(image) = kit_image(&harness, CARD_BASE) else {
            return;
        };
        assert_eq!(
            (image.width(), image.height()),
            (width, height),
            "card-base.png 的尺寸必须与实时绘制的底座一致"
        );
        let mut blit = surface(width, height);
        {
            let canvas = blit.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            kit.image_rect_with_sampling(
                &image,
                rect(0.0, 0.0, width as f32, height as f32),
                aurorix_render::kit::sampling_nearest(),
            );
        }
        let want = baked_base();
        let got = pixels(&mut blit);
        assert_eq!(want.len(), got.len());
        let mut diff = 0usize;
        for (index, (a, b)) in want.iter().zip(got.iter()).enumerate() {
            if a != b {
                diff += 1;
                if diff == 1 {
                    println!("首个差异在字节 {index}: {a} != {b}");
                }
            }
        }
        assert_eq!(diff, 0, "贴图必须与实时绘制的底座逐字节一致");
    }

    #[test]
    fn case_611_baked_header_band_matches_paint() {
        let harness = harness::Harness::new();
        let t = B50Theme::official();
        let (width, height) = band_size(t);
        let Some(image) = kit_image(&harness, HEADER_BAND) else {
            return;
        };
        assert_eq!(
            (image.width(), image.height()),
            (width, height),
            "header-band.png 的尺寸必须与渐变带一致"
        );
        let mut want = surface(width, height);
        {
            let canvas = want.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            paint_header_band(&kit, width as f32, height as f32);
        }
        let mut got = surface(width, height);
        {
            let canvas = got.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let kit = CanvasKit::with_chain(canvas, harness.context(), theme::chain());
            kit.image_rect_with_sampling(
                &image,
                rect(0.0, 0.0, width as f32, height as f32),
                aurorix_render::kit::sampling_nearest(),
            );
        }
        assert_eq!(pixels(&mut want), pixels(&mut got), "渐变色带贴图必须等价");
    }
}

use aurorix_render::skia_safe::{
    color_filters, image_filters, shaders, surfaces, BlendMode, ClipOp, Image, ImageInfo, ISize,
    Paint, Rect, TileMode,
};
use aurorix_render::{CanvasKit, Color};

use std::sync::OnceLock;

use crate::cards::core::tokens::Ink;
use crate::cards::core::warn;
use crate::cards::memo::{self, Memo};
use crate::cards::theme;

use super::skin::B50Theme;
use super::{card, rect, skin, sx, RS};

pub const CARD_BASE: &str = "b50/card-base.png";

pub const HEADER_BAND: &str = "b50/header-band.png";

fn bits(ink: Ink) -> u32 {
    u32::from_be_bytes([ink.0.r, ink.0.g, ink.0.b, ink.0.a])
}

pub fn band_stops() -> [(f32, Color); 3] {
    let band = skin().colors.header_band;
    [(0.0, band[0].0), (0.5, band[1].0), (1.0, band[2].0)]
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

/// 底座贴图只在配色/几何与经典主题完全一致时复用: 任何一处偏差都退回实时绘制.
fn classic_card(t: &B50Theme) -> bool {
    let base = B50Theme::official();
    t.card.frame == base.card.frame
        && t.card.corners == base.card.corners
        && t.card.stroke_width == base.card.stroke_width
        && t.card.stroke == base.card.stroke
        && t.card.inner_width == base.card.inner_width
        && t.card.inner_inset == base.card.inner_inset
        && t.card.inner_radius_inset == base.card.inner_radius_inset
        && t.card.shadow == base.card.shadow
        && t.card.shadow_near == base.card.shadow_near
        && t.card.glow == base.card.glow
        && t.colors.card_top == base.colors.card_top
        && t.colors.card_bottom == base.colors.card_bottom
        && t.colors.card_rim == base.colors.card_rim
        && t.colors.card_glow == base.colors.card_glow
        && t.colors.card_shadow == base.colors.card_shadow
        && t.colors.card_shadow_far == base.colors.card_shadow_far
}

/// 顶部色带贴图只在三段渐变色与经典主题一致时复用.
fn classic_band(t: &B50Theme) -> bool {
    t.colors.header_band == B50Theme::official().colors.header_band
}

fn card_base_key(t: &B50Theme, width: i32, height: i32) -> u64 {
    let colors: [u32; 8] = [
        bits(t.colors.card_top),
        bits(t.colors.card_bottom),
        bits(t.colors.card_rim),
        bits(t.colors.card_glow),
        bits(t.colors.card_shadow),
        bits(t.colors.card_shadow_far),
        bits(t.card.shadow.color),
        bits(t.card.shadow_near.color),
    ];
    let shape: [u32; 13] = [
        match t.card.frame {
            theme::FrameKind::Rounded => 1,
            theme::FrameKind::Chamfered => 2,
        },
        bits(t.card.stroke),
        t.card.stroke_width.to_bits(),
        t.card.inner_width.to_bits(),
        t.card.inner_inset.to_bits(),
        t.card.inner_radius_inset.to_bits(),
        t.card.corners[0].to_bits(),
        t.card.corners[1].to_bits(),
        t.card.corners[2].to_bits(),
        t.card.corners[3].to_bits(),
        t.card.shadow.dy.to_bits(),
        t.card.shadow_near.dy.to_bits(),
        t.card.shadow.sigma.to_bits(),
    ];
    memo::key_of(
        "cardbase1",
        (colors, shape, t.card.shadow_near.sigma.to_bits(), width, height),
    )
}

static CARD_BASE_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

fn live_card_base(kit: &CanvasKit<'_>, t: &B50Theme, width: i32, height: i32) -> Option<Image> {
    let key = card_base_key(t, width, height);
    memo::cached(&CARD_BASE_MEMO, key, || {
        let m = margin(t);
        let mut surface = aurorix_render::skia_safe::surfaces::raster_n32_premul((width, height))?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            canvas.translate((m, m));
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            card::paint_card_base(&inner, t, rect(0.0, 0.0, sx(t.grid.cw), sx(t.grid.ch)));
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

pub fn card_base(kit: &CanvasKit<'_>) -> Option<Image> {
    let t = skin();
    let (width, height) = base_size(&t);
    if classic_card(&t) {
        if let Some(image) = texture(kit, CARD_BASE, width, height) {
            return Some(image);
        }
    }
    live_card_base(kit, &t, width, height)
}

pub fn band_size(t: &B50Theme) -> (i32, i32) {
    ((t.canvas.width * RS) as i32, sx(t.header.band_h) as i32)
}

static HEADER_BAND_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

pub fn header_band(kit: &CanvasKit<'_>) -> Option<Image> {
    let t = skin();
    let (width, height) = band_size(&t);
    if classic_band(&t) {
        if let Some(image) = texture(kit, HEADER_BAND, width, height) {
            return Some(image);
        }
    }
    let band: [u32; 3] = t.colors.header_band.map(bits);
    let key = memo::key_of("band1", (band, width, height));
    memo::cached(&HEADER_BAND_MEMO, key, || {
        let mut surface = aurorix_render::skia_safe::surfaces::raster_n32_premul((width, height))?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            paint_header_band(&inner, width as f32, height as f32);
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

fn texture(kit: &CanvasKit<'_>, key: &str, width: i32, height: i32) -> Option<Image> {
    static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let texture = match kit.asset(key) {
        Ok(texture) => texture,
        Err(error) => {
            warn::once(
                &WARNED,
                format_args!("b50 贴图 {key} 取不到, 回落实时绘制: {error}"),
            );
            return None;
        }
    };
    let Some(image) = texture.image().cloned() else {
        warn::once(
            &WARNED,
            format_args!("b50 贴图 {key} 解不出来, 回落实时绘制"),
        );
        return None;
    };
    match (image.width(), image.height()) == (width, height) {
        true => Some(image),
        false => None,
    }
}

pub fn paint_card_base(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    card::paint_card_base(kit, t, area);
}

pub fn paint_header_band(kit: &CanvasKit<'_>, width: f32, height: f32) {
    super::fill_vertical(kit, rect(0.0, 0.0, width, height), &band_stops());
}

/// 毛玻璃折射底图相对整图的分辨率比例: 半分辨率 + 半 sigma 即可等价全分辨率深模糊.
pub const GLASS_SCALE: f32 = 0.5;

/// 亮度抬升 + 饱和度放大的颜色矩阵 (亚像素偏移以 0..1 计).
fn glass_matrix(offset: f32, saturation: f32) -> [f32; 20] {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;
    let inv = 1.0 - saturation;
    [
        inv * LR + saturation,
        inv * LG,
        inv * LB,
        0.0,
        offset,
        inv * LR,
        inv * LG + saturation,
        inv * LB,
        0.0,
        offset,
        inv * LR,
        inv * LG,
        inv * LB + saturation,
        0.0,
        offset,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// 极细磨砂微颗粒: 分形噪声 + SoftLight, 只用于消除暗色渐变的 Banding.
pub fn paint_grain(kit: &CanvasKit<'_>, area: Rect, opacity: f32) {
    if opacity <= 0.0 || area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    if alpha == 0 {
        return;
    }
    let Some(shader) = shaders::fractal_noise((0.75, 0.75), 2, 0.0, None::<ISize>) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    paint.set_alpha(alpha);
    paint.set_blend_mode(BlendMode::SoftLight);
    kit.canvas().draw_rect(area, &paint);
}

/// 把整张 wall_sheet 深度柔化 + 微提亮/提饱和, 供卡片做真实折射底图 (一次性烘焙).
pub fn wall_glass(
    _kit: &CanvasKit<'_>,
    sheet: &Image,
    width: i32,
    height: i32,
    sigma: f32,
) -> Option<Image> {
    if sigma <= 0.0 || width <= 0 || height <= 0 {
        return None;
    }
    let gw = ((width as f32 * GLASS_SCALE).round() as i32).max(1);
    let gh = ((height as f32 * GLASS_SCALE).round() as i32).max(1);
    let info = ImageInfo::new_n32_premul((gw, gh), None);
    let mut surface = surfaces::raster(&info, None, None)?;
    {
        let canvas = surface.canvas();
        canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
        canvas.scale((
            gw as f32 / width as f32,
            gh as f32 / height as f32,
        ));
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        if let Some(filter) = image_filters::blur(
            (sigma * GLASS_SCALE, sigma * GLASS_SCALE),
            TileMode::Clamp,
            None,
            None,
        ) {
            paint.set_image_filter(filter);
        }
        paint.set_color_filter(color_filters::matrix_row_major(
            &glass_matrix(0.03, 1.22),
            None,
        ));
        canvas.draw_image_rect_with_sampling_options(
            sheet,
            None,
            rect(0.0, 0.0, width as f32, height as f32),
            aurorix_render::sampling_linear(),
            &paint,
        );
    }
    Some(surface.image_snapshot())
}

fn shadow_key(t: &B50Theme, width: i32, height: i32) -> u64 {
    let colors: [u32; 2] = [bits(t.card.shadow.color), bits(t.card.shadow_near.color)];
    let shape: [u32; 10] = [
        t.card.shadow.dx.to_bits(),
        t.card.shadow.dy.to_bits(),
        t.card.shadow.sigma.to_bits(),
        t.card.shadow_near.dx.to_bits(),
        t.card.shadow_near.dy.to_bits(),
        t.card.shadow_near.sigma.to_bits(),
        t.card.corners[0].to_bits(),
        t.card.corners[1].to_bits(),
        t.card.corners[2].to_bits(),
        t.card.corners[3].to_bits(),
    ];
    memo::key_of("cardshadow1", (colors, shape, width, height))
}

static CARD_SHADOW_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

/// 只含外部投影的离屏贴图: 卡内被 ClipOp::Difference 挖空, 投影绝不弄脏半透明玻璃.
pub fn card_shadow_base(kit: &CanvasKit<'_>) -> Option<Image> {
    let t = skin();
    let (width, height) = base_size(&t);
    let key = shadow_key(&t, width, height);
    memo::cached(&CARD_SHADOW_MEMO, key, || {
        let m = margin(&t);
        let info = ImageInfo::new_n32_premul((width, height), None);
        let mut surface = surfaces::raster(&info, None, None)?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            canvas.translate((m, m));
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            let area = rect(0.0, 0.0, sx(t.grid.cw), sx(t.grid.ch));
            let outline = card::card_outline(&t, area);
            inner.canvas().save();
            inner.canvas().clip_path(&outline, ClipOp::Difference, true);
            card::paint_card_shadow(&inner, &t, area);
            inner.canvas().restore();
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

fn glass_tint_key(t: &B50Theme, width: i32, height: i32) -> u64 {
    memo::key_of(
        "glasstint1",
        (
            bits(t.colors.card_top),
            bits(t.colors.card_bottom),
            t.wall.grain_opacity.to_bits(),
            t.wall.paper_tooth_opacity.to_bits(),
            width,
            height,
        ),
    )
}

static GLASS_TINT_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

/// 黑曜石玻璃釉 + 极细磨砂: 与卡片等大的离屏贴图, 每张卡只做一次 1:1 贴图.
pub fn card_glass_tint(kit: &CanvasKit<'_>) -> Option<Image> {
    let t = skin();
    let (width, height) = (sx(t.grid.cw) as i32, sx(t.grid.ch) as i32);
    if width <= 0 || height <= 0 {
        return None;
    }
    let key = glass_tint_key(&t, width, height);
    memo::cached(&GLASS_TINT_MEMO, key, || {
        let info = ImageInfo::new_n32_premul((width, height), None);
        let mut surface = surfaces::raster(&info, None, None)?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            let area = rect(0.0, 0.0, width as f32, height as f32);
            card::paint_glass_glaze(&inner, &t, area);
            let tooth = t.wall.grain_opacity * 0.7 + t.wall.paper_tooth_opacity * 0.5;
            paint_grain(&inner, area, tooth);
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

#[cfg(test)]
mod tests {
    #[cfg(all(test, feature = "visual-tests"))]
    use aurorix_render::skia_safe::{surfaces, AlphaType, ColorType, ImageInfo};

    #[cfg(all(test, feature = "visual-tests"))]
    use super::*;
    #[cfg(all(test, feature = "visual-tests"))]
    use crate::cards::harness;
    #[cfg(all(test, feature = "visual-tests"))]
    use crate::cards::theme;

    #[cfg(all(test, feature = "visual-tests"))]
    fn surface(width: i32, height: i32) -> aurorix_render::skia_safe::Surface {
        surfaces::raster_n32_premul((width, height)).expect("烘焙表面")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn pixels(surface: &mut aurorix_render::skia_safe::Surface) -> Vec<u8> {
        let (width, height) = (surface.width(), surface.height());
        let info = ImageInfo::new((width, height), ColorType::RGBA8888, AlphaType::Premul, None);
        let row = width as usize * 4;
        let mut data = vec![0u8; row * height as usize];
        assert!(surface.read_pixels(&info, &mut data, row, (0, 0)));
        data
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn kit_image(harness: &harness::Harness, key: &str) -> Option<Image> {
        let mut scratch = surface(1, 1);
        let kit = CanvasKit::with_chain(scratch.canvas(), harness.context(), theme::chain());
        kit.asset(key).ok()?.image().cloned()
    }

    #[cfg(all(test, feature = "visual-tests"))]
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

    #[cfg(all(test, feature = "visual-tests"))]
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

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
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

    #[cfg(all(test, feature = "visual-tests"))]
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

    #[cfg(all(test, feature = "visual-tests"))]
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

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_missing_texture_degrades() {
        let harness = harness::Harness::new();
        let mut scratch = surface(1, 1);
        let kit = CanvasKit::with_chain(scratch.canvas(), harness.context(), theme::chain());
        assert!(
            texture(&kit, "b50/no-such-texture.png", 4, 4).is_none(),
            "缺失贴图必须降级成 None 而不是 panic"
        );
        assert!(
            texture(&kit, CARD_BASE, 1, 1).is_none(),
            "尺寸不符同样降级成 None"
        );
    }
}

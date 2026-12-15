use super::*;

use aurorix_render::{CanvasKit, Color, Gradient, GradientStop, LinearGradient, RadialGradient, TextStyle};
use aurorix_render::skia_safe::{AlphaType, BlendMode, ClipOp, ColorFilter, ColorType, Data, Image, ImageInfo, ISize, Paint, PathBuilder, Point, Rect, images, image_filters, shaders, TileMode};
use aurorix_render::skia_safe::canvas::SrcRectConstraint;
use crate::cards::core::pixels;
use crate::cards::{avatar, jacket_pool};
use crate::cards::memo::{Memo, self};
use crate::cards::sketch;
use crate::cards::theme::{B50Theme, self};
use crate::domain::{BoardKind, BoardRow};
use std::sync::OnceLock;
use super::card::{jacket_variant};

fn canvas_w(t: &B50Theme) -> f32 {
    t.canvas.width * RS
}

fn wide(text: &str) -> bool {
    text.chars().any(|ch| ch as u32 > 0x7F)
}

fn header_avatar_cy() -> f32 {
    let t = skin();
    sx(t.avatar.cy) + sx(t.header.drop)
}

fn avatar_cx() -> f32 {
    let t = skin();
    sx(t.avatar.cx) - sx(t.header.outdent)
}

fn avatar_r() -> f32 {
    let t = skin();
    sx(t.avatar.r)
}

fn plate_peak_at(left: f32) -> f32 {
    let frame_left = avatar_cx() - avatar::frame_half_width(avatar_r());
    header_avatar_cy() + (left - frame_left)
}

fn plate_peak(area: Rect) -> f32 {
    plate_peak_at(area.left()).clamp(area.top(), area.bottom())
}

fn plate_path(area: Rect, peak_y: f32) -> aurorix_render::skia_safe::Path {
    let top = area.top();
    let bottom = area.bottom();
    let d_top = (peak_y - top).max(0.0);
    let d_bottom = (bottom - peak_y).max(0.0);
    let mut builder = PathBuilder::new();
    builder.move_to((area.left() + d_top, top));
    builder.line_to((area.right() - d_top, top));
    builder.line_to((area.right(), peak_y));
    builder.line_to((area.right() - d_bottom, bottom));
    builder.line_to((area.left() + d_bottom, bottom));
    builder.line_to((area.left(), peak_y));
    builder.close();
    builder.detach()
}

fn b50_blur_sigma(radius: f32) -> f32 {
    let window = radius * 2.0 + 1.0;
    (((window * window - 1.0) / 12.0).max(0.0)).sqrt()
}

fn b50_mix(ink: Color, next: Color, ratio: f32) -> Color {
    if ratio <= 0.0 {
        return ink;
    }
    if ratio >= 1.0 {
        return next;
    }
    let blend = |a: u8, b: u8| -> u8 {
        (f64::from(a) + (f64::from(b) - f64::from(a)) * f64::from(ratio)) as u8
    };
    Color::new(
        blend(ink.r, next.r),
        blend(ink.g, next.g),
        blend(ink.b, next.b),
        blend(ink.a, next.a),
    )
}

fn b50_veil(kit: &CanvasKit<'_>, area: Rect, colors: &[Color], grain: bool) {
    if area.width() <= 0.0 || area.height() <= 0.0 || colors.is_empty() {
        return;
    }
    let last = colors.len().saturating_sub(1);
    let top = area.top();
    let height = area.height();
    let mut row = 0;
    while row < height.ceil() as i32 {
        let u = (f64::from(row) + 0.5) / f64::from(height);
        let mut ink = if last == 0 {
            colors[0]
        } else {
            let f = u * f64::from(last as u32);
            let index = (f as usize).min(last);
            if index >= last {
                colors[last]
            } else {
                b50_mix(colors[index], colors[index + 1], (f - index as f64) as f32)
            }
        };
        let absolute = (top + row as f32).round() as i32;
        if grain
            && (absolute as u32).wrapping_mul(0x9E37_79B1) & 0x8000 == 0
            && ink.r > 0
            && ink.g > 0
            && ink.b > 0
        {
            ink = Color::new(ink.r - 1, ink.g - 1, ink.b - 1, ink.a);
        }
        kit.fill_rect(rect(area.left(), top + row as f32, area.width(), 1.0), ink);
        row += 1;
    }
}

fn b50_vignette(kit: &CanvasKit<'_>, width: f32, height: f32) {
    let t = skin();
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let band = (height * 0.10).max(1.0);
    let peak = f32::from(t.colors.vignette.0.a);
    let paint_row = |y: f32, depth: f32| {
        let u = (depth / 0.10).min(1.0);
        let alpha = (1.0 - u) * (1.0 - u) * peak;
        if alpha >= 0.5 {
            kit.fill_rect(
                rect(0.0, y, width, 1.0),
                Color::new(t.colors.vignette.0.r, t.colors.vignette.0.g, t.colors.vignette.0.b, alpha as u8),
            );
        }
    };
    let mut row = 0;
    while row < band as i32 {
        paint_row(row as f32, (row as f32 + 0.5) / height);
        paint_row(
            height - band + row as f32,
            (band - row as f32 - 0.5) / height,
        );
        row += 1;
    }
}

fn b50_wash_ellipse(
    kit: &CanvasKit<'_>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    ink: Color,
    blend: BlendMode,
) {
    if rx <= 0.0 || ry <= 0.0 || ink.a == 0 {
        return;
    }
    let steps = 32;
    let mut items: Vec<GradientStop> = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let t = index as f32 / steps as f32;
        let fall = (1.0 - t) * (1.0 - t);
        let alpha = (f32::from(ink.a) * fall) as u8;
        items.push(GradientStop::new(t, Color::new(ink.r, ink.g, ink.b, alpha)));
    }
    let gradient = Gradient::Radial(RadialGradient::new(items).with_center(Point::new(0.0, 0.0)));
    let unit = rect(-1.0, -1.0, 2.0, 2.0);
    if let Some(mut paint) = radial_paint(&gradient, unit) {
        paint.set_blend_mode(blend);
        let canvas = kit.canvas();
        canvas.save();
        canvas.translate(Point::new(cx, cy));
        canvas.scale((rx, ry));
        canvas.draw_rect(unit, &paint);
        canvas.restore();
    }
}

fn blend_of(blend: theme::LayerBlend) -> BlendMode {
    match blend {
        theme::LayerBlend::SrcOver => BlendMode::SrcOver,
        theme::LayerBlend::Screen => BlendMode::Screen,
        theme::LayerBlend::SoftLight => BlendMode::SoftLight,
        theme::LayerBlend::Multiply => BlendMode::Multiply,
    }
}

fn b50_saturation(gain: f32) -> [f32; 20] {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;
    let inv = 1.0 - gain;
    [
        inv * LR + gain,
        inv * LG,
        inv * LB,
        0.0,
        0.0,
        inv * LR,
        inv * LG + gain,
        inv * LB,
        0.0,
        0.0,
        inv * LR,
        inv * LG,
        inv * LB + gain,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// 暗纸双色调印染矩阵: 先把亮度压进柔和的印刷动态范围, 再映射到 dark..light 之间,
/// 并按 mix 与原图保留的低饱和色相混合 (mix=0 时等于不印染).
fn b50_duotone_matrix(dark: Color, light: Color, mix: f32) -> [f32; 20] {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;
    const FLOOR: f32 = 0.18;
    const RANGE: f32 = 0.62;
    let m = mix.clamp(0.0, 1.0);
    let keep = 1.0 - m;
    let channel = |dark: u8, light: u8| -> (f32, f32) {
        let d = f32::from(dark) / 255.0;
        let h = f32::from(light) / 255.0;
        (d * (1.0 - FLOOR) + h * FLOOR, (h - d) * RANGE)
    };
    let (a_r, b_r) = channel(dark.r, light.r);
    let (a_g, b_g) = channel(dark.g, light.g);
    let (a_b, b_b) = channel(dark.b, light.b);
    [
        keep + m * b_r * LR,
        m * b_r * LG,
        m * b_r * LB,
        0.0,
        m * a_r,
        m * b_g * LR,
        keep + m * b_g * LG,
        m * b_g * LB,
        0.0,
        m * a_g,
        m * b_b * LR,
        m * b_b * LG,
        keep + m * b_b * LB,
        0.0,
        m * a_b,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// 靛紫色彩和谐: 保住亮度, 只把白平衡轻微拉向 tint (压掉杂绿/杂褐, 留冷紫暗蓝).
fn b50_harmony_matrix(weight: f32, tint: Color) -> [f32; 20] {
    let w = weight.clamp(0.0, 1.0);
    let luma = 0.2126 * f32::from(tint.r)
        + 0.7152 * f32::from(tint.g)
        + 0.0722 * f32::from(tint.b);
    let unit = match luma > 1.0 {
        true => 255.0 / luma,
        false => 1.0,
    };
    let factor = |c: u8| (1.0 - w) + w * (f32::from(c) * unit / 255.0);
    [
        factor(tint.r),
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        factor(tint.g),
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        factor(tint.b),
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// 底纹色彩滤镜: 饱和度 + 靛紫和谐; 两者都关时返回 None, 亮侧保持逐字节不变.
fn art_filter(t: &B50Theme) -> Option<ColorFilter> {
    let mut filter: Option<ColorFilter> = None;
    if (t.wall.art_saturation - 1.0).abs() > 0.001 {
        let matrix = b50_saturation(t.wall.art_saturation);
        filter = Some(aurorix_render::skia_safe::color_filters::matrix_row_major(
            &matrix, None,
        ));
    }
    if t.wall.art_harmony > 0.0 {
        let tint = t
            .wall
            .band_duotone
            .map(|duo| duo[1].0)
            .unwrap_or(t.colors.paper[2].0);
        let matrix = b50_harmony_matrix(t.wall.art_harmony, tint);
        let extra = aurorix_render::skia_safe::color_filters::matrix_row_major(&matrix, None);
        filter = Some(match filter {
            Some(inner) => {
                aurorix_render::skia_safe::color_filters::compose(extra.clone(), inner)
                    .unwrap_or(extra)
            }
            None => extra,
        });
    }
    filter
}

/// 细棉纸颗粒: 高密度分形噪声 SoftLight, 再叠一层极弱提亮颗粒.
fn paint_paper_tooth(kit: &CanvasKit<'_>, area: Rect, tooth: f32) {
    if tooth <= 0.0 || area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let Some(noise) = shaders::fractal_noise((0.65, 0.65), 2, 0.0, None::<ISize>) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(noise);
    paint.set_alpha((tooth.clamp(0.0, 1.0) * 255.0).round() as u8);
    paint.set_blend_mode(BlendMode::SoftLight);
    kit.canvas().draw_rect(area, &paint);
}
/// 和纸横向纤纹: 横向拉伸的湍流噪声 SoftLight.
fn paint_paper_fiber(kit: &CanvasKit<'_>, area: Rect, fiber: f32) {
    if fiber <= 0.0 || area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let Some(shader) = shaders::turbulence((0.035, 0.52), 2, 0.0, None::<ISize>) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    paint.set_alpha((fiber.clamp(0.0, 1.0) * 255.0).round() as u8);
    paint.set_blend_mode(BlendMode::SoftLight);
    kit.canvas().draw_rect(area, &paint);
}

/// 线性压暗矩阵: RGB 乘 scale 再加 offset (偏置以 0..1 计), 把曲绘高光压进暗纸动态范围.
fn b50_luma_matrix(scale: f32, offset: f32) -> [f32; 20] {
    [
        scale, 0.0, 0.0, 0.0, offset,
        0.0, scale, 0.0, 0.0, offset,
        0.0, 0.0, scale, 0.0, offset,
        0.0, 0.0, 0.0, 1.0, 0.0,
    ]
}

fn b50_tone_filter(keep: f32, gain: f32) -> ColorFilter {
    let keep = keep.clamp(0.0, 1.0);
    let spread = 1.0 - keep;
    let (lr, lg, lb) = (0.299_f32, 0.587_f32, 0.114_f32);
    let matrix: [f32; 20] = [
        (keep + spread * lr) * gain,
        spread * lg * gain,
        spread * lb * gain,
        0.0,
        0.0,
        spread * lr * gain,
        (keep + spread * lg) * gain,
        spread * lb * gain,
        0.0,
        0.0,
        spread * lr * gain,
        spread * lg * gain,
        (keep + spread * lb) * gain,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ];
    aurorix_render::skia_safe::color_filters::matrix_row_major(&matrix, None)
}

fn b50_cover_with(
    kit: &CanvasKit<'_>,
    key: &str,
    area: Rect,
    filter: Option<&ColorFilter>,
    anchor: f32,
    blur: f32,
) -> bool {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return false;
    }
    let Ok(texture) = kit.asset(key) else {
        return false;
    };
    let Some(image) = texture.image() else {
        return false;
    };
    let src = if anchor < 0.0 {
        aurorix_render::cover_source_rect(image, area)
    } else {
        let image_w = image.width() as f32;
        let image_h = image.height() as f32;
        let want = area.width() / area.height();
        if image_w / image_h > want {
            let crop_w = image_h * want;
            Rect::from_xywh((image_w - crop_w) / 2.0, 0.0, crop_w, image_h)
        } else {
            let crop_h = image_w / want;
            Rect::from_xywh(
                0.0,
                (image_h - crop_h) * anchor.clamp(0.0, 1.0),
                image_w,
                crop_h,
            )
        }
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    if let Some(filter) = filter {
        paint.set_color_filter(filter.clone());
    }
    if blur > 0.0 {
        if let Some(effect) = image_filters::blur((blur, blur), TileMode::Clamp, None, None) {
            paint.set_image_filter(effect);
        }
    }
    kit.canvas().draw_image_rect_with_sampling_options(
        image,
        Some((&src, SrcRectConstraint::Fast)),
        area,
        aurorix_render::sampling_for((src.width(), src.height()), area),
        &paint,
    );
    true
}

pub(super) fn b50_mask_band(kit: &CanvasKit<'_>, area: Rect, vertical: bool, from: u8, to: u8) {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let steps = 8u32;
    let mut items: Vec<GradientStop> = Vec::with_capacity(steps as usize + 1);
    for index in 0..=steps {
        let t = index as f32 / steps as f32;
        let eased = t * t * (3.0 - 2.0 * t);
        let alpha = (f32::from(from) + (f32::from(to) - f32::from(from)) * eased)
            .round()
            .clamp(0.0, 255.0) as u8;
        items.push(GradientStop::new(t, Color::new(255, 255, 255, alpha)));
    }
    let gradient = Gradient::Linear(if vertical {
        LinearGradient::vertical(items)
    } else {
        LinearGradient::horizontal(items)
    });
    let Ok(shader) = gradient.shader(area) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    paint.set_blend_mode(BlendMode::DstIn);
    kit.canvas().draw_rect(area, &paint);
}

fn b50_glow_text(
    kit: &CanvasKit<'_>,
    face: &TextStyle,
    value: &str,
    x: f32,
    baseline: f32,
    ink: Color,
    radius: f32,
) {
    if value.is_empty() || radius <= 0.0 || ink.a == 0 {
        return;
    }
    let Some(bounds) = sketch::ink_box(kit, face, value) else {
        return;
    };
    let pad = radius * 2.0;
    let area = Rect::from_ltrb(
        x + bounds.left() - pad,
        baseline + bounds.top() - pad,
        x + bounds.right() + pad,
        baseline + bounds.bottom() + pad,
    );
    let sigma = b50_blur_sigma(radius);
    kit.layer(
        area,
        f32::from(ink.a) / 255.0,
        BlendMode::SrcOver,
        |outer| {
            outer.blur_layer_in(area, sigma, |inner| {
                sketch::text(
                    inner,
                    face,
                    value,
                    x,
                    baseline,
                    Color::new(255, 255, 255, 255),
                );
            });
        },
    );
}

pub(super) fn draw_decals(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    if t.texts.decals.is_empty() {
        return;
    }
    let board = input.board.map(BoardKind::as_str).unwrap_or("-");
    for decal in &t.texts.decals {
        if decal.text.trim().is_empty() || decal.size <= 0.0 {
            continue;
        }
        let text = decal
            .text
            .replace("{{name}}", input.badge.name.as_str())
            .replace("{{board}}", board);
        let face = style(theme::FONT_TITLE, decal.size, decal.color.0);
        let x = sx(decal.x);
        let y = sx(decal.y);
        match decal.anchor.trim().to_ascii_lowercase().as_str() {
            "center" => {
                sketch::text_center(kit, &face, text.as_str(), x, y, decal.color.0);
            }
            "right" => {
                sketch::text_right(kit, &face, text.as_str(), x, y, decal.color.0);
            }
            _ => {
                sketch::text(kit, &face, text.as_str(), x, y, decal.color.0);
            }
        }
    }
}

pub(super) fn mean_rating(rows: &[&BoardRow]) -> f64 {
    if rows.is_empty() {
        return 0.0;
    }
    let sum: f64 = rows.iter().map(|row| row.rating).sum();
    sum / rows.len() as f64
}

pub(super) fn best_avg_label(base: &str, wanted: usize, count: usize) -> String {
    if count == 0 || count >= wanted {
        return base.to_string();
    }
    format!("BEST {count} AVG")
}

fn wall_seed_parts(input: &B50Input, rows: &[&BoardRow]) -> Vec<String> {
    let mut parts: Vec<String> = Vec::with_capacity(1 + rows.len() * 3);
    parts.push(match input.board {
        Some(board) => board.as_str().to_string(),
        None => String::from("-"),
    });
    for row in rows {
        parts.push(row.song_id.clone());
        parts.push(row.difficulty.as_str().to_string());
        parts.push(row.score.to_string());
    }
    parts
}

pub(super) fn wall_jacket(
    input: &B50Input,
    rows: &[&BoardRow],
    art: Option<&str>,
) -> Option<String> {
    if let Some(id) = art.map(str::trim).filter(|id| !id.is_empty()) {
        return Some(id.to_string());
    }
    let parts = wall_seed_parts(input, rows);
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    if let Some(id) = jacket_pool::board_art(&refs) {
        return Some(id.to_string());
    }
    let ids: Vec<String> = rows
        .iter()
        .filter(|row| !row.song_id.is_empty())
        .map(|row| jacket_variant(row))
        .collect();
    if ids.is_empty() {
        return None;
    }
    let seed = jacket_pool::seed64(&refs);
    Some(ids[(seed % ids.len() as u64) as usize].clone())
}

fn image_pixels(image: &Image) -> Option<(Vec<u8>, usize, usize, usize)> {
    let width = image.width();
    let height = image.height();
    if width <= 0 || height <= 0 {
        return None;
    }
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let row = (width as usize) * 4;
    let mut data = vec![0u8; row * height as usize];
    let hint = aurorix_render::skia_safe::image::CachingHint::Allow;
    if !image.read_pixels(&info, &mut data, row, (0, 0), hint) {
        return None;
    }
    Some((data, row, width as usize, height as usize))
}

fn art_luma(r: u8, g: u8, b: u8) -> f64 {
    0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b)
}

fn art_clamp(value: f64) -> u8 {
    if value <= 0.0 {
        0
    } else if value >= 255.0 {
        255
    } else {
        (value + 0.5) as u8
    }
}

fn art_shrink(data: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let sx = sw as f64 / dw as f64;
    let sy = sh as f64 / dh as f64;
    let mut out = vec![0u8; dw * dh * 4];
    for oy in 0..dh {
        let y0 = (oy as f64 * sy) as usize;
        let mut y1 = ((oy + 1) as f64 * sy) as usize;
        if y1 <= y0 {
            y1 = y0 + 1;
        }
        if y1 > sh {
            y1 = sh;
        }
        for ox in 0..dw {
            let x0 = (ox as f64 * sx) as usize;
            let mut x1 = ((ox + 1) as f64 * sx) as usize;
            if x1 <= x0 {
                x1 = x0 + 1;
            }
            if x1 > sw {
                x1 = sw;
            }
            let mut sr = 0.0;
            let mut sg = 0.0;
            let mut sb = 0.0;
            let mut sa = 0.0;
            let mut n = 0.0;
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let at = (yy * sw + xx) * 4;
                    let a = f64::from(data[at + 3]);
                    sr += f64::from(data[at]) * a;
                    sg += f64::from(data[at + 1]) * a;
                    sb += f64::from(data[at + 2]) * a;
                    sa += a;
                    n += 1.0;
                }
            }
            if n == 0.0 || sa == 0.0 {
                continue;
            }
            let at = (oy * dw + ox) * 4;
            out[at] = art_clamp(sr / sa + 0.5);
            out[at + 1] = art_clamp(sg / sa + 0.5);
            out[at + 2] = art_clamp(sb / sa + 0.5);
            out[at + 3] = art_clamp(sa / n + 0.5);
        }
    }
    out
}


fn art_normalize(px: &mut [u8], center: f64, below: f64, span: f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    let mut i = 0;
    while i + 3 < px.len() {
        let luma = art_luma(px[i], px[i + 1], px[i + 2]);
        if luma < lo {
            lo = luma;
        }
        if luma > hi {
            hi = luma;
        }
        i += 4;
    }
    if !lo.is_finite() || !hi.is_finite() {
        return;
    }
    if hi - lo < 1.0 {
        hi = lo + 1.0;
    }
    let mut i = 0;
    while i + 3 < px.len() {
        let luma = art_luma(px[i], px[i + 1], px[i + 2]);
        let want = center - below + (luma - lo) / (hi - lo) * span;
        let k = if luma > 1.0 { want / luma } else { 1.0 };
        px[i] = art_clamp(f64::from(px[i]) * k);
        px[i + 1] = art_clamp(f64::from(px[i + 1]) * k);
        px[i + 2] = art_clamp(f64::from(px[i + 2]) * k);
        i += 4;
    }
}

const PLATE_W: f32 = 214.0;

const PLATE_BLUR: f32 = 4.3;

static WALL_MEMO: OnceLock<Memo<WallSheet>> = OnceLock::new();

fn wall_sheet_key(input: &B50Input, rows: &[&BoardRow], width: i32, height: i32) -> u64 {
    let theme = theme::current();
    let variant = wall_jacket(input, rows, theme.b50().wall.art.as_deref()).unwrap_or_default();
    memo::key_of("wall4", (theme.name.as_str(), theme.digest(), variant, width, height))
}

pub(super) fn wall_sheet(kit: &CanvasKit<'_>, input: &B50Input, rows: &[&BoardRow]) -> Option<WallSheet> {
    let info = kit.canvas().image_info();
    let (width, height) = (info.width(), info.height());
    if width <= 0 || height <= 0 {
        return None;
    }
    let key = wall_sheet_key(input, rows, width, height);
    memo::cached_large(&WALL_MEMO, key, || {
        let sheet = wall_sheet_build(kit, input, rows, width, height)?;
        let bytes = sheet.width as usize * sheet.height as usize * 4;
        Some((sheet, bytes))
    })
}

fn wall_sheet_build(
    kit: &CanvasKit<'_>,
    input: &B50Input,
    rows: &[&BoardRow],
    width: i32,
    height: i32,
) -> Option<WallSheet> {
    let t = skin();
    let mut surface = aurorix_render::skia_safe::surfaces::raster_n32_premul((width, height))?;
    {
        let canvas = surface.canvas();
        canvas.clear(aurorix_render::skia_safe::Color4f::new(1.0, 1.0, 1.0, 1.0));
        canvas.scale((
            width as f32 / canvas_w(&t),
            height as f32 / canvas_h(&t),
        ));
        let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
        draw_wall(&inner, input, rows);
    }
    let image = surface.image_snapshot();
    let glass = super::bake::wall_glass(kit, &image, width, height, t.card.backdrop_blur_sigma);
    Some(WallSheet {
        image,
        width,
        height,
        glass,
    })
}

pub(super) fn draw_wall_sheet(kit: &CanvasKit<'_>, sheet: &WallSheet) {
    if sheet.width <= 0 || sheet.height <= 0 {
        return;
    }
    let canvas = kit.canvas();
    canvas.save();
    canvas.reset_matrix();
    canvas.draw_image_with_sampling_options(
        &sheet.image,
        (0.0, 0.0),
        aurorix_render::kit::sampling_nearest(),
        None,
    );
    canvas.restore();
}

static PLATE_MEMO: OnceLock<Memo<ArtPlate>> = OnceLock::new();

type ContentBox = (f32, f32, f32, f32);

static CONTENT_MEMO: OnceLock<Memo<ContentBox>> = OnceLock::new();

pub(crate) fn content_box_cached(image: &Image, key: &str) -> Option<(f32, f32, f32, f32)> {
    let memo_key = memo::key_of("content", (key, image.width(), image.height()));
    memo::cached(&CONTENT_MEMO, memo_key, || {
        content_box(image).map(|area| (area, 32))
    })
}

fn wall_art_plate(kit: &CanvasKit<'_>, key: &str) -> Option<(Vec<u8>, usize, usize)> {
    let luma = f64::from(paper_luma(&skin()));
    memo::cached(
        &PLATE_MEMO,
        memo::key_of("plate", (key, luma.to_bits())),
        || {
            wall_art_plate_build(kit, key).map(|plate| {
                let bytes = plate.0.len();
                (plate, bytes)
            })
        },
    )
}

fn wall_art_plate_build(kit: &CanvasKit<'_>, key: &str) -> Option<(Vec<u8>, usize, usize)> {
    let texture = kit.asset(key).ok()?;
    let image = texture.image()?;
    let (data, _row, sw, sh) = image_pixels(image)?;
    if sw == 0 || sh == 0 {
        return None;
    }
    let dw = (PLATE_W * RS).round().max(1.0) as usize;
    let dh = sh * dw / sw;
    if dh == 0 {
        return None;
    }
    let radius = (PLATE_BLUR * RS).round().max(1.0) as usize;
    let mut plate = art_shrink(&data, sw, sh, dw, dh);
    pixels::blur_pass(&mut plate, dw, dh, radius, true);
    pixels::blur_pass(&mut plate, dw, dh, radius, false);
    let luma = paper_luma(&skin());
    let (center, below, span) = match luma >= 128.0 {
        true => (f64::from(luma), 40.0, 46.0),
        false => (36.0, 17.0, 34.0),
    };
    art_normalize(&mut plate, center, below, span);
    Some((plate, dw, dh))
}

fn draw_plate_cover(kit: &CanvasKit<'_>, data: &[u8], dw: usize, dh: usize, area: Rect) {
    let info = ImageInfo::new(
        (dw as i32, dh as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let data = aurorix_render::skia_safe::Data::new_copy(data);
    let Some(image) = aurorix_render::skia_safe::images::raster_from_data(&info, data, dw * 4)
    else {
        return;
    };
    let scale = (area.width() / dw as f32).max(area.height() / dh as f32);
    let w = dw as f32 * scale;
    let h = dh as f32 * scale;
    let x = area.left() + (area.width() - w) / 2.0;
    let y = area.top() + (area.height() - h) / 2.0;
    match art_filter(&skin()) {
        Some(filter) => {
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            paint.set_color_filter(filter);
            kit.canvas().draw_image_rect_with_sampling_options(
                &image,
                None,
                rect(x, y, w, h),
                aurorix_render::sampling_linear(),
                &paint,
            );
        }
        None => {
            kit.image_rect(&image, rect(x, y, w, h));
        }
    }
}

fn paper_luma(t: &B50Theme) -> f32 {
    let paper = t.colors.paper[2].0;
    0.2126 * f32::from(paper.r) + 0.7152 * f32::from(paper.g) + 0.0722 * f32::from(paper.b)
}

pub(super) fn draw_wall(kit: &CanvasKit<'_>, input: &B50Input, rows: &[&BoardRow]) {
    let t = skin();
    let width = canvas_w(&t);
    let height = canvas_h(&t);
    let full = rect(0.0, 0.0, width, height);
    b50_veil(kit, full, &[t.colors.paper[0].0, t.colors.paper[1].0, t.colors.paper[2].0, t.colors.paper[3].0], false);
    if let Some(variant) = wall_jacket(input, rows, t.wall.art.as_deref()) {
        let key = format!("jackets/{variant}.jpg");
        let thumb = format!("jacket_thumbs/{variant}.jpg");
        let key = if kit.asset(&key).is_ok() {
            Some(key)
        } else {
            None
        };
        let plate_key = if kit.asset(&thumb).is_ok() {
            Some(thumb)
        } else {
            key.clone()
        };
        if let Some(plate_key) = plate_key.as_deref() {
            if let Some((plate, dw, dh)) = wall_art_plate(kit, plate_key) {
                draw_plate_cover(kit, &plate, dw, dh, full);
            }
        }
        if let Some(key) = key {
            let veil = t.colors.wall_veil.map(|ink| ink.0);
            b50_veil(kit, full, &veil, true);
            let band = rect(0.0, 0.0, width, (f64::from(height) * 0.42) as f32);
            let mut filter = b50_tone_filter(t.wall.band_keep, 1.0);
            if (t.wall.band_luma_scale - 1.0).abs() > 0.001
                || t.wall.band_luma_offset.abs() > 0.001
            {
                let matrix = b50_luma_matrix(t.wall.band_luma_scale, t.wall.band_luma_offset);
                let luma =
                    aurorix_render::skia_safe::color_filters::matrix_row_major(&matrix, None);
                filter = aurorix_render::skia_safe::color_filters::compose(luma.clone(), filter)
                    .unwrap_or(luma);
            }
            if let Some(duo) = t.wall.band_duotone {
                let matrix = b50_duotone_matrix(duo[0].0, duo[1].0, t.wall.band_duotone_mix);
                let duotone =
                    aurorix_render::skia_safe::color_filters::matrix_row_major(&matrix, None);
                filter = aurorix_render::skia_safe::color_filters::compose(duotone.clone(), filter)
                    .unwrap_or(duotone);
            }
            let fade = band.height() * 0.36;
            kit.layer(
                rect(0.0, 0.0, width, band.bottom() + 2.0),
                1.0,
                BlendMode::SrcOver,
                |inner| {
                    b50_cover_with(inner, &key, band, Some(&filter), 0.10, t.wall.band_blur_sigma);
                    let fade_stops = t.colors.wall_band_fade.map(|ink| ink.0);
                    b50_veil(inner, band, &fade_stops, true);
                    b50_mask_band(
                        inner,
                        rect(0.0, band.bottom() - fade, width, fade + 2.0),
                        true,
                        255,
                        0,
                    );
                },
            );
        }
    }
    b50_wash_ellipse(
        kit,
        sx(1120.0),
        sx(90.0),
        sx(640.0),
        sx(540.0),
        t.colors.wall_bloom.0,
        blend_of(t.wall.bloom_blend),
    );
    b50_vignette(kit, width, height);
    draw_header_band(kit, &t);
    super::bake::paint_grain(kit, full, t.wall.grain_opacity);
    paint_paper_tooth(kit, full, t.wall.paper_tooth_opacity);
    paint_paper_fiber(kit, full, t.wall.paper_fiber_opacity);
}

pub(super) fn draw_header_band(kit: &CanvasKit<'_>, t: &B50Theme) {
    let band = rect(0.0, 0.0, canvas_w(t), sx(t.header.band_h));
    match super::bake::header_band(kit) {
        Some(image) => {
            kit.image_rect_with_sampling(&image, band, aurorix_render::kit::sampling_nearest());
        }
        None => super::bake::paint_header_band(kit, band.width(), band.height()),
    }
}

pub(super) fn draw_header(kit: &CanvasKit<'_>, input: &B50Input, rows: &[&BoardRow]) {
    draw_logo(kit);
    draw_kicker(kit, input);
    draw_header_shadow(kit, input);
    draw_header_plate(kit, input);
    draw_avatar(kit, input);
    draw_stats(kit, input, rows);
}

fn draw_logo(kit: &CanvasKit<'_>) {
    let t = skin();
    let Some((data, w, h)) = logo_mark(kit) else {
        return;
    };
    if w == 0 || h == 0 {
        return;
    }
    let width = w as f32;
    let height = h as f32;
    let x = (t.header.logo_x - t.header.logo_ink_offset) * RS;
    let y = (t.header.logo_y - (4.0 * RS).round()) * RS;
    let info = ImageInfo::new(
        (w as i32, h as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let Some(image) = images::raster_from_data(&info, Data::new_copy(&data), w * 4) else {
        return;
    };
    kit.image_rect(&image, rect(x, y, width, height));
}

static LOGO_MARK_PIXELS: OnceLock<Memo<(Vec<u8>, usize, usize)>> = OnceLock::new();

fn logo_mark(kit: &CanvasKit<'_>) -> Option<(Vec<u8>, usize, usize)> {
    let t = skin();
    let tint = match t.colors.logo_tint {
        Some(ink) => u32::from_be_bytes([ink.0.r, ink.0.g, ink.0.b, ink.0.a]),
        None => 0,
    };
    let key = memo::key_of(
        "logo1",
        (
            t.header.logo_w.to_bits(),
            t.header.logo_cut.to_bits(),
            t.header.logo_plate_from.to_bits(),
            t.header.logo_plate_to.to_bits(),
            t.header.logo_ink_alpha,
            tint,
        ),
    );
    memo::cached(&LOGO_MARK_PIXELS, key, || {
        logo_mark_build(kit).map(|mark| {
            let bytes = mark.0.len();
            (mark, bytes)
        })
    })
}

fn logo_mark_build(kit: &CanvasKit<'_>) -> Option<(Vec<u8>, usize, usize)> {
    let t = skin();
    (|| {
            let texture = kit.asset("logo/arcaea_logo.png").ok()?;
            let image = texture.image()?;
            let (src, row, w, h) = image_pixels(image)?;
            let mut ink = vec![0u8; src.len()];
            for y in 0..h {
                for x in 0..w {
                    let i = y * row + x * 4;
                    let a = f64::from(src[i + 3]);
                    if a == 0.0 {
                        continue;
                    }
                    let r = f64::from(src[i]);
                    let g = f64::from(src[i + 1]);
                    let b = f64::from(src[i + 2]);
                    let lum = 0.299 * r + 0.587 * g + 0.114 * b;
                    let mut f = 1.0;
                    if lum > t.header.logo_plate_from {
                        f = 1.0 - (lum - t.header.logo_plate_from) / (t.header.logo_plate_to - t.header.logo_plate_from);
                        if f <= 0.0 {
                            continue;
                        }
                    }
                    let alpha = logo_round(a * f);
                    if alpha == 0 {
                        continue;
                    }
                    let (out_r, out_g, out_b) = match t.colors.logo_tint {
                        Some(tint) => (tint.0.r, tint.0.g, tint.0.b),
                        None => (logo_round(r * f), logo_round(g * f), logo_round(b * f)),
                    };
                    ink[i] = out_r;
                    ink[i + 1] = out_g;
                    ink[i + 2] = out_b;
                    ink[i + 3] = alpha;
                }
            }
            let cut = (h as f64 * f64::from(t.header.logo_cut)) as usize;
            let cut = cut.clamp(1, h);
            let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0usize, 0usize);
            for y in 0..cut {
                for x in 0..w {
                    if ink[y * row + x * 4 + 3] <= t.header.logo_ink_alpha {
                        continue;
                    }
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
            if x1 < x0 || y1 < y0 {
                return None;
            }
            let (mw, mh) = (x1 - x0 + 1, y1 - y0 + 1);
            let mut mark = vec![0u8; mw * mh * 4];
            for y in 0..mh {
                let from = (y0 + y) * row + x0 * 4;
                let to = y * mw * 4;
                mark[to..to + mw * 4].copy_from_slice(&ink[from..from + mw * 4]);
            }
            let dw = sx(t.header.logo_w).round() as usize;
            let dh = (dw as f32 * mh as f32 / mw as f32).round() as usize;
            if dw == 0 || dh == 0 {
                return None;
            }
            Some((logo_resize(&mark, mw, mh, dw, dh), dw, dh))
        })()
}

fn logo_round(value: f64) -> u8 {
    if value <= 0.0 {
        0
    } else if value >= 255.0 {
        255
    } else {
        (value + 0.5) as u8
    }
}

fn logo_resize(src: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let mut out = vec![0u8; dw * dh * 4];
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 {
        return out;
    }
    let sx = sw as f64 / dw as f64;
    let sy = sh as f64 / dh as f64;
    for oy in 0..dh {
        let y0 = (oy as f64 * sy) as usize;
        let mut y1 = ((oy + 1) as f64 * sy) as usize;
        if y1 <= y0 {
            y1 = y0 + 1;
        }
        let y1 = y1.min(sh);
        for ox in 0..dw {
            let x0 = (ox as f64 * sx) as usize;
            let mut x1 = ((ox + 1) as f64 * sx) as usize;
            if x1 <= x0 {
                x1 = x0 + 1;
            }
            let x1 = x1.min(sw);
            let (mut sr, mut sg, mut sb, mut sa, mut n) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * sw + x) * 4;
                    let a = f64::from(src[i + 3]);
                    sr += f64::from(src[i]) * a;
                    sg += f64::from(src[i + 1]) * a;
                    sb += f64::from(src[i + 2]) * a;
                    sa += a;
                    n += 1.0;
                }
            }
            if n == 0.0 || sa == 0.0 {
                continue;
            }
            let o = (oy * dw + ox) * 4;
            out[o] = logo_round(sr / sa);
            out[o + 1] = logo_round(sg / sa);
            out[o + 2] = logo_round(sb / sa);
            out[o + 3] = logo_round(sa / n);
        }
    }
    out
}

fn draw_kicker(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    let kicker = board_kicker(input.board);
    let face = style(theme::FONT_TITLE, t.header.kicker_size, t.colors.ink_label.0);
    let x = sx(t.header.logo_x + t.header.kicker_pad);
    let baseline = sx(t.header.logo_rule_y - t.header.kicker_lift);
    sketch::text_spaced(
        kit,
        &face,
        kicker.as_str(),
        x,
        baseline,
        t.colors.ink_label.0,
        sf(t.header.kicker_spacing),
    );
}

fn header_plate(
    kit: &CanvasKit<'_>,
    input: &B50Input,
    char_left: Option<f32>,
) -> Option<HeaderPlate> {
    let t = skin();
    let name = input.badge.name.trim();
    if name.is_empty() {
        return None;
    }
    let k = avatar_r() / (t.plate.h * 0.8);
    let plate_h = t.plate.h * k;
    let base_size = plate_h * t.plate.name_cap / t.plate.cap_height;
    let mut size = base_size;
    let inner_pad = (t.plate.h * t.plate.inner_pad_ratio) * k;
    let left_pad = (t.plate.h * t.plate.left_pad_ratio) * k;
    let x0 = (sx(t.avatar.cx) - avatar_r()) - sx(t.header.outdent);
    let y0 = header_avatar_cy() - plate_h / 2.0;
    let peak_y = plate_peak_at(x0);
    let avatar_w = 2.0 * avatar_r();
    let mut right = grid_x0() + 3.0 * grid_dw();
    if let Some(left) = char_left {
        let limit = left - sx(16.0);
        if limit < right {
            right = limit;
        }
    }
    let cap_w = (right - x0).min(sx(t.plate.max_w));
    if cap_w <= 0.0 {
        return None;
    }
    let mut tail = sx(t.plate.tail);
    let mut pad_r = left_pad;
    let mut pad_l = inner_pad;
    let ink_h = |size: f32| size * 0.9;
    let width_of = |text_w: f32, size: f32, tail: f32, pad_r: f32, pad_l: f32| -> f32 {
        let wedge = (peak_y - (y0 + plate_h / 2.0)) + ink_h(size) / 2.0;
        avatar_w
            + pad_l
            + text_w
            + wedge
            + pad_r
            + tail
            + tail * t.plate.name_shift
            + sx(t.plate.slack)
    };
    let name_style = |size: f32| style(theme::FONT_NARROW_BOLD, size / RS, t.colors.ink_name.0);
    let measure = |size: f32| sketch::text_width(kit, &name_style(size), name);
    let mut text_w = measure(size);
    if let Some(over) = Some(width_of(text_w, size, tail, pad_r, pad_l) - cap_w) {
        if over > 0.0 {
            let cut = over.min(tail);
            tail -= cut;
            let over = over - cut;
            if over > 0.0 {
                let cut = over.min(pad_r * 0.6);
                pad_r -= cut;
                let over = over - cut;
                if over > 0.0 {
                    pad_l -= over.min(pad_l * 0.5);
                }
            }
        }
    }
    if width_of(text_w, size, tail, pad_r, pad_l) > cap_w {
        let fixed = width_of(0.0, size, tail, pad_r, pad_l);
        if text_w > 0.0 {
            let per_size = text_w / size;
            if per_size > 0.0 {
                let fitted = (cap_w - fixed) / per_size;
                size = fitted
                    .max(base_size * t.plate.name_min_ratio)
                    .min(size);
                text_w = measure(size);
            }
        }
    }
    let mut w = width_of(text_w, size, tail, pad_r, pad_l).min(cap_w);
    let want = grid_x0() + t.plate.right_cols * grid_dw() - x0;
    if want > w {
        w = want.min(cap_w);
    }
    if w <= 0.0 {
        return None;
    }
    let wedge = (peak_y - (y0 + plate_h / 2.0)) + ink_h(size) / 2.0;
    let diamond_right = x0 + avatar_w + sx(5.0);
    let right_inner = x0 + w;
    let name_gap = sx(8.0);
    let span = right_inner - wedge - diamond_right - 2.0 * name_gap;
    if span <= 0.0 {
        return None;
    }
    let mut text = name.to_string();
    if text_w > span {
        let per_size = text_w / size;
        if per_size > 0.0 {
            let fitted = (span / per_size).max(base_size * t.plate.name_min_ratio);
            size = fitted.min(size);
            text_w = measure(size);
        }
        if text_w > span {
            text = sketch::ellipsize(kit, &name_style(size), name, span);
        }
    }
    Some(HeaderPlate {
        area: rect(x0, y0, w, plate_h),
        name: text,
        cx: (diamond_right + right_inner) / 2.0,
        cy: y0 + plate_h / 2.0,
        size,
    })
}

fn plate_area(input: &B50Input, kit: &CanvasKit<'_>) -> Option<Rect> {
    let char_left = char_area(kit, input).map(|(dst, _, _)| dst.left());
    header_plate(kit, input, char_left).map(|plate| plate.area)
}

fn draw_header_shadow(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    let Some(area) = plate_area(input, kit) else {
        return;
    };
    let peak = plate_peak(area);
    let shape = plate_path(area, peak);
    let halo = avatar_r() + sx(5.0);
    let cut = header_cut_path(area, peak, avatar_cx(), header_avatar_cy(), halo);
    let canvas = kit.canvas();
    let dy = sx(10.0);
    let bounds = shape.bounds();
    let bounds = Rect::from_ltrb(
        bounds.left(),
        bounds.top() + dy,
        bounds.right(),
        bounds.bottom() + dy,
    );
    canvas.save();
    canvas.clip_rect(bounds, ClipOp::Intersect, false);
    canvas.clip_path(&cut, ClipOp::Difference, true);
    stamp_cast(kit, &shape, t.colors.header_shadow.0, 0.0, dy);
    canvas.restore();
}

fn header_cut_path(
    area: Rect,
    peak: f32,
    cx: f32,
    cy: f32,
    halo: f32,
) -> aurorix_render::skia_safe::Path {
    let mut builder = PathBuilder::new();
    let top = area.top();
    let bottom = area.bottom();
    let d_top = (peak - top).max(0.0);
    let d_bottom = (bottom - peak).max(0.0);
    builder.move_to((area.left() + d_top, top));
    builder.line_to((area.right() - d_top, top));
    builder.line_to((area.right(), peak));
    builder.line_to((area.right() - d_bottom, bottom));
    builder.line_to((area.left() + d_bottom, bottom));
    builder.line_to((area.left(), peak));
    builder.close();
    builder.move_to((cx, cy - halo));
    builder.line_to((cx + halo, cy));
    builder.line_to((cx, cy + halo));
    builder.line_to((cx - halo, cy));
    builder.close();
    builder.detach()
}

fn stamp_cast(
    kit: &CanvasKit<'_>,
    shape: &aurorix_render::skia_safe::Path,
    ink: Color,
    dx: f32,
    dy: f32,
) {
    let canvas = kit.canvas();
    canvas.save();
    canvas.translate((dx, dy));
    canvas.draw_path(shape, &solid(ink));
    canvas.restore();
}

pub(crate) fn player_block_area(kit: &CanvasKit<'_>, input: &B50Input) -> Option<Rect> {
    let char_left = char_area(kit, input).map(|(dst, _, _)| dst.left());
    let plate = header_plate(kit, input, char_left)?;
    let half = crate::cards::avatar::frame_half_width(avatar_r());
    let cx = avatar_cx();
    let cy = header_avatar_cy();
    let left = (cx - half).min(plate.area.left());
    let right = (cx + half).max(plate.area.right());
    let top = (cy - half).min(plate.area.top());
    let bottom = (cy + half).max(plate.area.bottom());
    if right <= left || bottom <= top {
        return None;
    }
    Some(rect(left, top, right - left, bottom - top))
}

pub(crate) fn draw_player_block(kit: &CanvasKit<'_>, input: &B50Input) {
    draw_header_plate(kit, input);
    draw_avatar(kit, input);
}

fn draw_header_plate(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    let char_left = char_area(kit, input).map(|(dst, _, _)| dst.left());
    let Some(plate) = header_plate(kit, input, char_left) else {
        return;
    };
    let peak = plate_peak(plate.area);
    let shape = plate_path(plate.area, peak);
    let painted = input
        .badge
        .banner
        .as_deref()
        .map(|banner| kit.asset(banner).is_ok())
        .unwrap_or(false);
    let (ink, glow) = if painted {
        match t.colors.plate_banner_veil {
            Some(veil) => {
                crate::cards::player::banner_plate_dyed(
                    kit,
                    plate.area,
                    input.badge.banner.as_deref(),
                    true,
                    t.colors.plate_under.0,
                    crate::cards::player::BannerDye {
                        tint: t.colors.plate_banner_tint.map(|tint| tint.0),
                        veil: Some(veil.0),
                        desat: t.plate.banner_desat,
                    },
                );
                (t.colors.plate_name.0, Color::new(0, 0, 0, 0))
            }
            None => crate::cards::player::banner_plate_with_under(
                kit,
                plate.area,
                input.badge.banner.as_deref(),
                true,
                t.colors.plate_under.0,
            ),
        }
    } else {
        kit.canvas()
            .draw_path(&shape, &solid(t.colors.plate_fallback.0));
        if let Some(rim) = t.colors.plate_rim {
            let clear = Color::new(rim.0.r, rim.0.g, rim.0.b, 0);
            let fade = 0.45_f32;
            let gradient = sketch::gradient_stops(&[(0.0, rim.0), (fade, clear), (1.0, clear)]);
            if let Some(paint) = shader_paint(&gradient, plate.area, Style::Stroke, sf(1.0)) {
                kit.canvas().draw_path(&shape, &paint);
            }
        }
        (t.colors.plate_name.0, Color::new(0, 0, 0, 0))
    };
    let size = plate.size.round().max(1.0) as u32;
    let name_style = theme::style(theme::FONT_NARROW_BOLD, size, ink);
    let Some(bounds) = sketch::ink_box(kit, &name_style, &plate.name) else {
        return;
    };
    let x = plate.cx.round() - (bounds.left() + bounds.right()) / 2.0 + sx(t.plate.name_optical);
    let baseline = (plate.cy - (bounds.top() + bounds.bottom()) / 2.0 + 0.5).round();
    if glow.a != 0 {
        b50_glow_text(
            kit,
            &name_style,
            &plate.name,
            x,
            baseline,
            glow,
            sx(3.0).max(1.0),
        );
    }
    match t.colors.plate_banner_veil {
        Some(_) => {
            let pad = sx(8.0);
            let width = (bounds.right() - bounds.left()).max(1.0);
            let area = Rect::from_ltrb(
                x - pad,
                baseline - size as f32 - pad,
                x + width + pad,
                baseline + pad,
            );
            kit.drop_shadow_in(
                area,
                Color::new(0x05, 0x07, 0x10, 0x88),
                0.0,
                sf(1.0),
                sf(1.5),
                |inner| sketch::text(inner, &name_style, &plate.name, x, baseline, ink),
            );
        }
        None => {
            sketch::text(kit, &name_style, &plate.name, x, baseline, ink);
        }
    }
}

fn draw_avatar(kit: &CanvasKit<'_>, input: &B50Input) {
    let frame = crate::cards::avatar::resolved_frame(input.badge.ptt, input.rank_frame.or(input.badge.frame));
    let avatar = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.badge.ptt)
        .with_frame(frame)
        .with_global_rank(input.badge.global_rank);
    avatar::draw(kit, avatar_cx(), header_avatar_cy(), avatar_r(), &avatar);
}

fn draw_stats(kit: &CanvasKit<'_>, input: &B50Input, rows: &[&BoardRow]) {
    let t = skin();
    let stats = header_stats(input, rows, STAT_DECIMALS);
    if stats.is_empty() {
        return;
    }
    let col_w = grid_dw();
    let x0 = sx(t.grid.x0);
    let top = sx(t.stats.top) + sx(t.header.drop);
    let base_label = top + sx(t.stats.label_top);
    let base_value = top + sx(t.stats.value_top);
    let paper0 = t.colors.paper[0].0;
    let paper0_luma = 0.2126 * f32::from(paper0.r)
        + 0.7152 * f32::from(paper0.g)
        + 0.0722 * f32::from(paper0.b);
    let accent = accent_rgb(input.board);
    let tick = match paper0_luma < 128.0 {
        // 暗侧: 向浅月白轻混, 让竖色条在深纸上重新立住
        true => {
            let mixed = b50_mix(accent, Color::new(0xE6, 0xE6, 0xEB, 255), 0.08);
            Color::new(mixed.r, mixed.g, mixed.b, 0xCC)
        }
        false => {
            let mixed = mix_with_paper(accent, paper0, 0.72);
            Color::new(mixed.r, mixed.g, mixed.b, 0xCC)
        }
    };
    let bounds = rect(
        x0,
        top - sx(6.0),
        stats.len() as f32 * col_w,
        sx(58.0) + sx(6.0),
    );
    let body = |inner: &CanvasKit<'_>| {
        for (index, (label, value)) in stats.iter().enumerate() {
            let x = x0 + index as f32 * col_w;
            let label_style = if wide(label) {
                style(theme::FONT_NARROW, t.stats.label_wide, t.colors.ink_stat_label.0)
            } else {
                style(theme::FONT_TITLE, t.stats.label_size, t.colors.ink_stat_label.0)
            };
            let value_style = if wide(value) {
                style(theme::FONT_NARROW, t.stats.value_wide, t.colors.ink_stat.0)
            } else {
                style(theme::FONT_TITLE, t.stats.value_size, t.colors.ink_stat.0)
            };
            let label_box = sketch::ink_box(inner, &label_style, label);
            let value_box = sketch::ink_box(inner, &value_style, value);
            let label_left = label_box.map(|ink| ink.left()).unwrap_or(0.0);
            let label_top = label_box.map(|ink| ink.top()).unwrap_or(0.0);
            let value_left = value_box.map(|ink| ink.left()).unwrap_or(0.0);
            let value_bottom = value_box.map(|ink| ink.bottom()).unwrap_or(0.0);
            let tick_top = base_label + label_top;
            sketch::fill_round(
                inner,
                rect(
                    x,
                    tick_top,
                    sx(2.0).max(2.0),
                    base_value + value_bottom - tick_top,
                ),
                sf(1.0),
                tick,
            );
            sketch::text_spaced(
                inner,
                &label_style,
                label,
                x + sx(t.stats.gap) - label_left,
                base_label,
                t.colors.ink_stat_label.0,
                sf(2.0),
            );
            sketch::text(
                inner,
                &value_style,
                value,
                x + sx(t.stats.gap) - sx(1.0) - value_left,
                base_value,
                t.colors.ink_stat.0,
            );
        }
    };
    let blend = match t.stats.blend {
        theme::StatsBlend::Multiply => BlendMode::Multiply,
        theme::StatsBlend::SrcOver => BlendMode::SrcOver,
    };
    kit.layer(bounds, t.stats.opacity, blend, body);
}

fn content_box(image: &Image) -> Option<(f32, f32, f32, f32)> {
    let (data, row, width, height) = image_pixels(image)?;
    if width == 0 || height == 0 {
        return None;
    }
    const STEP: usize = 2;
    const MIN_RUN: usize = 8;
    let mut min_y: isize = -1;
    let mut max_y: isize = -1;
    for y in 0..height {
        let mut hits = 0usize;
        let mut x = 0usize;
        while x < width {
            if data[y * row + x * 4 + 3] > 16 {
                hits += 1;
            }
            x += STEP;
        }
        if hits >= MIN_RUN {
            if min_y < 0 {
                min_y = y as isize;
            }
            max_y = y as isize;
        }
    }
    if min_y < 0 {
        return Some((0.0, 0.0, width as f32, height as f32));
    }
    let mut min_x = width as isize;
    let mut max_x: isize = -1;
    for x in 0..width {
        let mut hits = 0usize;
        let mut y = min_y as usize;
        while y <= max_y as usize {
            if data[y * row + x * 4 + 3] > 16 {
                hits += 1;
            }
            y += STEP;
        }
        if hits >= MIN_RUN / 2 {
            if (x as isize) < min_x {
                min_x = x as isize;
            }
            if (x as isize) > max_x {
                max_x = x as isize;
            }
        }
    }
    if max_x < min_x {
        min_x = 0;
        max_x = width as isize;
    }
    let step = STEP as isize;
    let x0 = (min_x - step).max(0);
    let y0 = (min_y - step).max(0);
    let x1 = (max_x + step).min(width as isize);
    let y1 = (max_y + step).min(height as isize);
    Some((x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32))
}

fn char_area(kit: &CanvasKit<'_>, input: &B50Input) -> Option<(Rect, Rect, String)> {
    let t = skin();
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(t.character.default_key.as_str());
    let texture = kit.asset(key).ok()?;
    let image = texture.image()?;
    let (cx, cy, cw, ch) = content_box_cached(image, key)?;
    if cw <= 0.0 || ch <= 0.0 {
        return None;
    }
    let head_h = top10_y0() - sx(t.header.logo_y);
    let vis_top = sx(t.character.top);
    let gap = sx(t.character.gap);
    let mut vis_h = head_h * t.character.height_mul;
    let max_vis_h = top10_y0() - vis_top - gap;
    if vis_h > max_vis_h {
        vis_h = max_vis_h;
    }
    let mut h = vis_h.trunc();
    let y0 = vis_top;
    if h <= 0.0 {
        return None;
    }
    let vis_bottom = top10_y0() - sx(t.character.visible_lift);
    let keep = (vis_bottom - y0) / h;
    let mut sh = ch;
    if keep > 0.0 && keep < 1.0 {
        let cropped = (ch * keep).trunc();
        if cropped <= 0.0 {
            return None;
        }
        sh = cropped;
        h = vis_bottom - y0;
    }
    if h <= 0.0 {
        return None;
    }
    let w = h * cw / sh;
    let x0 = (canvas_w(&t) - grid_x0() - sx(t.character.right_pad)) - w;
    Some((rect(x0, y0, w, h), rect(cx, cy, cw, sh), key.to_string()))
}

type CharSheet = Image;

static CHAR_MEMO: OnceLock<Memo<CharSheet>> = OnceLock::new();

fn char_sheet(
    kit: &CanvasKit<'_>,
    t: &B50Theme,
    key: &str,
    source: &Image,
    src: Rect,
    dst: Rect,
) -> Option<Image> {
    let left = dst.left().floor();
    let top = dst.top().floor();
    let width = (dst.right().ceil() - left) as i32;
    let height = (dst.bottom().ceil() - top) as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    let memo_key = memo::key_of(
        "char1",
        (
            key,
            width,
            height,
            dst.left().to_bits(),
            dst.top().to_bits(),
            dst.width().to_bits(),
            dst.height().to_bits(),
            t.character.bottom_fade.to_bits(),
        ),
    );
    memo::cached(&CHAR_MEMO, memo_key, || {
        let mut surface =
            aurorix_render::skia_safe::surfaces::raster_n32_premul((width, height))?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            canvas.translate((-left, -top));
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            inner.canvas().draw_image_rect_with_sampling_options(
                source,
                Some((&src, SrcRectConstraint::Fast)),
                dst,
                aurorix_render::sampling_for((src.width(), src.height()), dst),
                &paint,
            );
            let fade = dst.height() * t.character.bottom_fade;
            b50_mask_band(
                &inner,
                rect(dst.left(), dst.bottom() - fade, dst.width(), fade),
                true,
                255,
                0,
            );
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

pub(super) fn draw_character(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    let Some((dst, src, key)) = char_area(kit, input) else {
        return;
    };
    let Ok(texture) = kit.asset(&key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    b50_wash_ellipse(
        kit,
        dst.left() + dst.width() / 2.0,
        dst.top() + dst.height() * 2.0 / 5.0,
        dst.width() * 9.0 / 10.0,
        dst.height() * 7.0 / 10.0,
        t.colors.char_glow.0,
        blend_of(t.character.glow_blend),
    );
    let Some(sheet) = char_sheet(kit, &t, &key, image, src, dst) else {
        return;
    };
    let left = dst.left().floor();
    let top = dst.top().floor();
    kit.image_rect_with_sampling(
        &sheet,
        rect(left, top, sheet.width() as f32, sheet.height() as f32),
        aurorix_render::kit::sampling_nearest(),
    );
}

pub(super) fn draw_footer(kit: &CanvasKit<'_>, input: &B50Input) {
    let t = skin();
    let last_card_bottom = best10_y0() + 7.0 * row_dh() + card_h();
    let line_y = (last_card_bottom + canvas_h(&t)) / 2.0 + sx(t.footer.base_lift);
    let face = style(theme::FONT_NARROW, t.footer.size, t.colors.ink_label.0);
    if let Some(stamp) = input.generated_at.as_deref() {
        let text = format!("{}{stamp}", t.texts.footer_left);
        sketch::text(kit, &face, &text, grid_x0(), line_y, t.colors.ink_label.0);
    }
    let credit = if input.cn {
        t.texts.footer_right_cn.clone()
    } else {
        t.texts.footer_right_intl.clone()
    };
    let right = canvas_w(&t) - grid_x0();
    let width = sketch::text_width(kit, &face, &credit);
    sketch::text(kit, &face, &credit, right - width, line_y, t.colors.ink_label.0);
}

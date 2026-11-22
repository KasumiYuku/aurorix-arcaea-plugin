use super::*;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use aurorix_render::skia_safe::{AlphaType, ColorType, Image, ImageInfo};
use chrono::FixedOffset;

use crate::cards::avatar;

use crate::domain::clear_asset;

pub(super) fn draw_result_titles(kit: &CanvasKit<'_>, input: &ScoreInput) {
    if !input.title.is_empty() {
        let style = font_text(48.0);
        let x = dr(TITLE_CX) - ink_center_x(kit, &style, &input.title);
        put_left(kit, &style, &input.title, x, dvy(TITLE_ROW), WHITE);
    }
    if !input.artist.is_empty() {
        let style = font_text(28.0);
        let x = dr(TITLE_CX) - ink_center_x(kit, &style, &input.artist);
        put_left(kit, &style, &input.artist, x, dvy(ARTIST_ROW), WHITE);
    }
}

#[derive(Debug, Clone, Copy)]
struct CharFit {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Clone, Copy)]
struct CharClip {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    u0: f64,
    v0: f64,
    u1: f64,
    v1: f64,
}

#[derive(Debug, Clone, Copy, Default)]
struct CharInk {
    top: i32,
    bottom: i32,
    left: i32,
    right: i32,
    cx: i32,
    cy: i32,
}

fn fit_char_sprite(art_w: f64, art_h: f64, canvas_h: f64, id: i32) -> CharFit {
    if art_w <= 0.0 || art_h <= 0.0 || canvas_h <= 0.0 {
        return CharFit {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        };
    }
    let layer_top = (canvas_h - CHAR_LAYER_H) / 2.0;
    let t = clamp_unit((canvas_h - CHAR_LAYER_H) / CHAR_SCREEN_SHIFT_R);
    let (dx_a, dy_a) = char_offset_a(id, t);
    let (dx_b, dy_b) = char_offset_b(id, t);
    CharFit {
        x: CHAR_NODE_X + CHAR_GLOBAL_DX + CHAR_ACTION_DX + dx_a + dx_b,
        y: layer_top + (CHAR_LAYER_H - CHAR_NODE_POS_Y) - CHAR_SCREEN_SHIFT_Y * t - dy_a - dy_b,
        w: art_w * CHAR_ART_SCALE,
        h: art_h * CHAR_ART_SCALE,
    }
}

fn place_result_character(fit: CharFit, ink: CharInk, art_w: f64, id: i32) -> CharFit {
    if fit.w <= 0.0 || art_w <= 0.0 || ink.top < 0 {
        return fit;
    }
    let scale = fit.w / art_w;
    let mut out = fit;
    out.y = TOP_BAR_H - ink.top as f64 * scale;
    if !char_offset_known(id) {
        let cx = fit.x + ink.cx as f64 * scale;
        if cx < CHAR_UNKNOWN_CX {
            out.x += CHAR_UNKNOWN_CX - cx;
        }
    }
    out.x += keyed_value(CHAR_FINE_DX, id);
    out.y += keyed_value(CHAR_FINE_DY, id);
    out
}

fn char_clip_rect(fit: CharFit, canvas_w: f64, canvas_h: f64) -> CharClip {
    let empty = CharClip {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
        u0: 0.0,
        v0: 0.0,
        u1: 0.0,
        v1: 0.0,
    };
    if fit.w <= 0.0 || fit.h <= 0.0 {
        return empty;
    }
    let x0 = fit.x.max(0.0);
    let y0 = fit.y.max(0.0);
    let x1 = (fit.x + fit.w).min(canvas_w);
    let y1 = (fit.y + fit.h).min(canvas_h);
    if x1 <= x0 || y1 <= y0 {
        return empty;
    }
    CharClip {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
        u0: (x0 - fit.x) / fit.w,
        u1: (x1 - fit.x) / fit.w,
        v0: (y0 - fit.y) / fit.h,
        v1: (y1 - fit.y) / fit.h,
    }
}

fn ink_static() -> &'static Mutex<HashMap<String, CharInk>> {
    static CACHE: OnceLock<Mutex<HashMap<String, CharInk>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn content_ink_box(image: &Image) -> CharInk {
    let width = image.width();
    let height = image.height();
    let mut ink = CharInk {
        top: -1,
        bottom: -1,
        left: -1,
        right: -1,
        cx: 0,
        cy: 0,
    };
    if width <= 0 || height <= 0 {
        return ink;
    }
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut data = vec![0u8; (width as usize) * (height as usize) * 4];
    let hint = aurorix_render::skia_safe::image::CachingHint::Allow;
    if !image.read_pixels(&info, &mut data, (width as usize) * 4, (0, 0), hint) {
        return ink;
    }
    let mut wsum = 0.0f64;
    let mut xsum = 0.0f64;
    let mut ysum = 0.0f64;
    for y in 0..height {
        let mut hit = false;
        for x in 0..width {
            let index = ((y as usize) * (width as usize) + x as usize) * 4;
            let alpha = data[index + 3];
            if alpha <= JUDGE_INK_ALPHA {
                continue;
            }
            hit = true;
            if ink.left < 0 || x < ink.left {
                ink.left = x;
            }
            if x > ink.right {
                ink.right = x;
            }
            let weight = alpha as f64;
            wsum += weight;
            xsum += weight * x as f64;
            ysum += weight * y as f64;
        }
        if hit {
            if ink.top < 0 {
                ink.top = y;
            }
            ink.bottom = y;
        }
    }
    if wsum > 0.0 {
        ink.cx = (xsum / wsum).round() as i32;
        ink.cy = (ysum / wsum).round() as i32;
    }
    ink
}

fn char_ink(kit: &CanvasKit<'_>, key: &str, image: &Image) -> CharInk {
    if let Ok(cache) = ink_static().lock() {
        if let Some(hit) = cache.get(key) {
            return *hit;
        }
    }
    let computed = content_ink_box(image);
    if let Ok(mut cache) = ink_static().lock() {
        cache.insert(key.to_string(), computed);
    }
    let _ = kit;
    computed
}

fn luma_static() -> &'static Mutex<HashMap<String, u32>> {
    static CACHE: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn banner_mean_luma(image: &Image) -> f64 {
    let width = image.width();
    let height = image.height();
    if width <= 0 || height <= 0 {
        return 0.0;
    }
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let mut data = vec![0u8; (width as usize) * (height as usize) * 4];
    let hint = aurorix_render::skia_safe::image::CachingHint::Allow;
    if !image.read_pixels(&info, &mut data, (width as usize) * 4, (0, 0), hint) {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut count = 0usize;
    let mut y = 0i32;
    while y < height {
        let mut x = 0i32;
        while x < width {
            let index = ((y as usize) * (width as usize) + x as usize) * 4;
            if data[index + 3] >= 200 {
                sum += 0.299 * data[index] as f64
                    + 0.587 * data[index + 1] as f64
                    + 0.114 * data[index + 2] as f64;
                count += 1;
            }
            x += 8;
        }
        y += 8;
    }
    if count == 0 {
        return 0.0;
    }
    sum / count as f64
}

fn cached_luma(kit: &CanvasKit<'_>, key: &str) -> Option<f64> {
    if let Ok(cache) = luma_static().lock() {
        if let Some(hit) = cache.get(key) {
            return Some(*hit as f64 / 1000.0);
        }
    }
    let image = image_of(kit, key)?;
    let value = banner_mean_luma(&image);
    if let Ok(mut cache) = luma_static().lock() {
        cache.insert(key.to_string(), (value * 1000.0).round() as u32);
    }
    Some(value)
}

fn name_plate_ink(kit: &CanvasKit<'_>, banner: Option<&str>) -> Color {
    let Some(key) = banner else {
        return WHITE;
    };
    match cached_luma(kit, key) {
        Some(luma) if luma > 150.0 => NAME_PLATE_LIGHT_INK,
        _ => WHITE,
    }
}

pub(super) fn draw_result_character(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let key = input
        .badge
        .character
        .clone()
        .unwrap_or_else(|| String::from(DEFAULT_CHARACTER));
    let Some(image) = image_of(kit, &key) else {
        return;
    };
    let (art_w, art_h) = image_size(&image);
    let id = char_id_from_key(&key).unwrap_or(-1);
    let mut fit = fit_char_sprite(art_w, art_h, VIEW_H, id);
    if fit.w <= 0.0 || fit.h <= 0.0 {
        return;
    }
    let ink = char_ink(kit, &key, &image);
    if ink.top < 0 {
        return;
    }
    let art = stem_of(&key);
    if let Some(scale) = art_scale_of(&art) {
        if scale > 0.0 && scale != 1.0 {
            let old_w = fit.w;
            fit.w *= scale;
            fit.h *= scale;
            let s_old = old_w / art_w;
            let s_new = fit.w / art_w;
            fit.x += ink.cx as f64 * (s_old - s_new);
        }
    }
    fit = place_result_character(fit, ink, art_w, id);
    fit.x += art_dx_of(&art);
    fit.y += art_dy_of(&art);
    let clip = char_clip_rect(fit, DESIGN_W, SCORE_VIEW_H);
    if clip.w <= 0.0 || clip.h <= 0.0 {
        return;
    }
    let src = ltrb(
        (clip.u0 * art_w).round() as f32,
        (clip.v0 * art_h).round() as f32,
        (clip.u1 * art_w).round() as f32,
        (clip.v1 * art_h).round() as f32,
    );
    if src.width() <= 0.0 || src.height() <= 0.0 {
        return;
    }
    let dst = srect(clip.x, clip.y, clip.x + clip.w, clip.y + clip.h);
    blit(kit, &image, Some(src), dst, 255);
}

pub(super) fn draw_result_clear(kit: &CanvasKit<'_>, input: &ScoreInput) {
    if !input.has_clear() {
        return;
    }
    let file = clear_asset(input.clear_type());
    let Some(image) = image_of(kit, file) else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let target_w = 600.0;
    let target_h = target_w * ih / iw;
    let dst = ccenter(TITLE_CX, VIEW_MID - 312.0, target_w, target_h);
    blit(kit, &image, None, dst, 255);
}

pub(super) fn recall_asset(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Past => "difficulty/max-recall-past.png",
        Difficulty::Present => "difficulty/max-recall-present.png",
        Difficulty::Beyond => "difficulty/max-recall-beyond.png",
        Difficulty::Eternal => "difficulty/max-recall-eternal.png",
        Difficulty::Future => "difficulty/max-recall-future.png",
        Difficulty::Ins => "difficulty/max-recall-inscribed.png",
    }
}

pub(super) fn diff_name(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Past => "PAST",
        Difficulty::Present => "PRESENT",
        Difficulty::Beyond => "BEYOND",
        Difficulty::Eternal => "ETERNAL",
        Difficulty::Future => "FUTURE",
        Difficulty::Ins => "INSCRIBED",
    }
}

pub(super) fn diff_color(difficulty: Difficulty) -> Color {
    match difficulty {
        Difficulty::Past => Color::rgb(38, 181, 217),
        Difficulty::Present => Color::rgb(181, 206, 105),
        Difficulty::Future => Color::rgb(160, 59, 128),
        Difficulty::Beyond => Color::rgb(207, 32, 62),
        Difficulty::Eternal => Color::rgb(137, 116, 164),
        Difficulty::Ins => Color::rgb(56, 85, 198),
    }
}

pub(super) fn level_mark(input: &ScoreInput) -> (String, bool) {
    let level = input.level.trim();
    if let Some(rest) = level.strip_suffix('+') {
        return (rest.trim().to_string(), true);
    }
    if !level.is_empty() {
        return (level.to_string(), false);
    }
    if let Some(constant) = input.constant.filter(|constant| *constant > 0.0) {
        let tenth = (constant * 10.0).round() as i64;
        return (format!("{}", tenth / 10), tenth % 10 >= 7);
    }
    (String::new(), false)
}

pub(super) fn draw_result_difficulty(kit: &CanvasKit<'_>, input: &ScoreInput) {
    if let Some(image) = image_of(kit, recall_asset(input.difficulty)) {
        let dst = ccenter(
            135.0,
            492.36,
            391.0 * JUDGE_ART_SCALE,
            110.0 * JUDGE_ART_SCALE,
        );
        blit(kit, &image, None, dst, 255);
    }
    let exo34 = font_latin(34.0);
    let l2_20 = font_text(20.0);
    let (value, plus) = level_mark(input);
    if !value.is_empty() {
        let shift = match plus {
            true => LEVEL_INK_SHIFT,
            false => 0.0,
        };
        let ink_x = dr(54.0) + shift - ink_center_x(kit, &exo34, &value);
        let ink_y = dqy(491.893) - LEVEL_INK_RISE + ink_center_y(kit, &exo34, &value);
        draw(kit, &exo34, &value, ink_x + dr(2.0), ink_y + dr(2.0), SHADOW);
        draw(kit, &exo34, &value, ink_x, ink_y, WHITE);
        if plus {
            put_left(kit, &exo34, "+", dr(68.0), dqy(501.789), WHITE);
        }
    }
    put_left_flat(
        kit,
        &l2_20,
        diff_name(input.difficulty),
        dr(96.0),
        dqy(504.267),
        diff_color(input.difficulty),
    );
    let (stamp, label) = match input.play_at {
        Some(at) => {
            let offset = FixedOffset::east_opt(8 * 3600).expect("固定时区");
            (
                at.with_timezone(&offset)
                    .format("%Y-%m-%d %H:%M")
                    .to_string(),
                "Played At ",
            )
        }
        None => (
            Utc::now()
                .with_timezone(&FixedOffset::east_opt(8 * 3600).expect("固定时区"))
                .format("%Y-%m-%d %H:%M")
                .to_string(),
            "Created At ",
        ),
    };
    let style = font_text(14.0);
    put_left_flat(
        kit,
        &style,
        &format!("{label}{stamp}"),
        dr(98.0),
        dqy(477.0),
        POTENTIAL_INK,
    );
}

fn draw_result_top_strip(kit: &CanvasKit<'_>, theme: Theme) {
    let Some(image) = themed_image(kit, theme.clone(), "topbar/top_bar_bg.png") else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let x0 = dr(TOP_STRIP_LEFT);
    let y0 = dr(0.0);
    let dst = ltrb(x0, y0, x0 + dr(iw), y0 + dr(ih));
    blit(kit, &image, None, dst, 255);
}

fn draw_name_plate(kit: &CanvasKit<'_>, banner: Option<&str>) {
    let plate = srect(PLATE_LEFT, 0.0, PLATE_RIGHT, TOP_BAND_H);
    if plate.width() <= 0.0 || plate.height() <= 0.0 {
        return;
    }
    let peak = dr(PLATE_PEAK);
    let mid = peak + 0.5;
    let top_d = (mid - plate.top()).abs();
    let bot_d = (plate.bottom() - mid).abs();
    let points = [
        (plate.left() + top_d, plate.top()),
        (plate.right() - top_d, plate.top()),
        (plate.right(), mid),
        (plate.right() - bot_d, plate.bottom()),
        (plate.left() + bot_d, plate.bottom()),
        (plate.left(), mid),
    ];
    clip_polygon(kit, &points, || {
        match banner.and_then(|key| image_of(kit, key)) {
            Some(image) => blit(kit, &image, None, plate, 255),
            None => {
                kit.fill_rect(plate, NAME_PLATE_FALLBACK);
            }
        }
    });
}

fn draw_avatar(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let avatar = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.badge.ptt)
        .with_frame(input.rating_frame.or(input.badge.frame))
        .with_global_rank(input.badge.global_rank);
    let cx = dr(AVATAR_CX);
    let cy = dr(AVATAR_CY);
    let radius = dr(AVATAR_SIZE) / 2.0;
    avatar::draw_icon_and_border(kit, cx, cy, radius, &avatar);
    if let Some(rank) = avatar.global_rank {
        avatar::draw_rank_text_at(kit, cx, cy, radius, rank);
    }
}

pub(super) fn rating_badge_key(frame: Option<i32>, ptt: Option<f64>) -> String {
    match (ptt.filter(|value| *value > 0.0), crate::cards::avatar::resolved_frame(ptt, frame)) {
        (Some(_), Some(frame)) => format!("{RATING_KEY_DIR}/rating_{frame}.png"),
        _ => format!("{RATING_KEY_DIR}/rating_off.png"),
    }
}

pub(super) fn split_ptt(ptt: f64) -> (String, String) {
    let text = format!("{ptt:.3}");
    match text.split_once('.') {
        Some((head, tail)) => (head.to_string(), format!(".{tail}")),
        None => (text, String::new()),
    }
}

fn draw_runs_outlined(
    kit: &CanvasKit<'_>,
    runs: &[(TextStyle, f32, String)],
    base: f32,
    edge: Color,
) {
    for (dx, dy) in RING8 {
        for (style, x, text) in runs {
            draw(kit, style, text, x + dx, base + dy, edge);
        }
    }
    for (style, x, text) in runs {
        draw(kit, style, text, *x, base, WHITE);
    }
}

fn draw_ptt_digits(kit: &CanvasKit<'_>, cx: f32, cy: f32, size: f64, ptt: Option<f64>) {
    let int_face = font_number(size);
    let (head, tail) = match ptt {
        Some(value) => split_ptt(value),
        None => (String::from("--"), String::new()),
    };
    let dec_face = if tail.is_empty() {
        int_face.clone()
    } else {
        font_number(size * PTT_DEC_RATIO)
    };
    let head_width = width(kit, &int_face, &head);
    let ink_left = ink_edge(kit, &int_face, &head, true);
    let ink_right = if tail.is_empty() {
        head_width
    } else {
        head_width + ink_edge(kit, &dec_face, &tail, false)
    };
    let x = cx - (ink_left + ink_right) / 2.0;
    let base = cy + ink_center_y(kit, &int_face, &head);
    let mut runs: Vec<(TextStyle, f32, String)> = Vec::new();
    runs.push((int_face, x, head));
    if !tail.is_empty() {
        runs.push((dec_face, x + head_width, tail));
    }
    draw_runs_outlined(kit, &runs, base, PTT_EDGE);
}

pub(super) fn draw_result_top_bar(kit: &CanvasKit<'_>, input: &ScoreInput, face: Face) {
    let theme = input.theme.clone();
    draw_result_top_strip(kit, theme);
    let title_face = font_text(24.0);
    let name_face = font_latin(26.0);
    put_left_ink(
        kit,
        &title_face,
        face.page_title(),
        dr(18.0),
        dr(TOP_TEXT_ROW),
        INK_TOP,
    );
    if !input.badge.name.is_empty() {
        draw_name_plate(kit, input.badge.banner.as_deref());
        let ink = name_plate_ink(kit, input.badge.banner.as_deref());
        put_center_ink(
            kit,
            &name_face,
            &input.badge.name,
            dr((PLATE_LEFT + PLATE_RIGHT) / 2.0),
            dr(TOP_BAND_H / 2.0),
            ink,
        );
    }
    draw_avatar(kit, input);
    let ptt = input.ptt_or_badge();
    let area = srect(656.0, 39.0, 701.0, 82.0);
    let badge = rating_badge_key(input.rating_frame, ptt);
    let drawn = match image_of(kit, &badge) {
        Some(image) => {
            blit(kit, &image, sketch::rating_crop(&badge), area, 255);
            true
        }
        None => false,
    };
    if ptt.is_some() || drawn {
        draw_ptt_digits(kit, dr(678.5), dr(60.5), PTT_INT_SIZE, ptt);
    }
    put_left_ink(
        kit,
        &title_face,
        &format!("Generated by {BOT_NAME}"),
        dr(WATERMARK_LEFT),
        dr(TOP_TEXT_ROW),
        INK_TOP,
    );
}

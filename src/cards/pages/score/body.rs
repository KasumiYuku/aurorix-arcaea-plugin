use super::*;

use aurorix_render::skia_safe::{BlendMode, ColorFilter, color_filters};

use crate::domain::{format_rating, grade_asset};

pub(super) fn draw_potential_row(kit: &CanvasKit<'_>, input: &ScoreInput, word_dx: f64) {
    let label = font_text(19.0);
    put_center(
        kit,
        &label,
        "POTENTIAL",
        dr(525.0 + word_dx),
        dvy(456.0),
        WHITE,
    );
    let value = font_score(22.0);
    let constant = input.constant.unwrap_or(0.0);
    put_left(
        kit,
        &value,
        &format!("{constant:.1}  >"),
        dr(631.0 + word_dx),
        dvy(456.0),
        WHITE,
    );
    put_left(
        kit,
        &value,
        &format_rating(input.rating),
        dr(701.0 + word_dx),
        dvy(456.0),
        WHITE,
    );
}

fn difficulty_suffix(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Past => "pst",
        Difficulty::Present => "prs",
        Difficulty::Beyond => "byd",
        Difficulty::Eternal => "etr",
        Difficulty::Future => "ftr",
        Difficulty::Ins => "ins",
    }
}

fn split_key(key: &str) -> (&str, &str) {
    match key.rsplit_once('/') {
        Some((dir, name)) => (dir, name),
        None => ("", key),
    }
}

pub(super) fn jacket_candidates(input: &ScoreInput) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    if !input.song_id.is_empty() {
        let suffix = difficulty_suffix(input.difficulty);
        keys.push(format!("jackets/{}_{suffix}.jpg", input.song_id));
        keys.push(format!("jackets/{}.jpg", input.song_id));
        keys.push(format!("jacket_thumbs/{}_{suffix}.jpg", input.song_id));
        keys.push(format!("jacket_thumbs/{}.jpg", input.song_id));
    }
    let Some(raw) = input.jacket.as_deref() else {
        return keys;
    };
    let key = raw.trim();
    if key.is_empty() {
        return Vec::new();
    }
    let (dir, file) = split_key(key);
    let (stem, ext) = match file.rsplit_once('.') {
        Some((stem, ext)) => (stem, ext),
        None => (file, "jpg"),
    };
    if dir.is_empty() || dir == "jackets" {
        keys.push(format!(
            "jackets/{stem}_{}.{ext}",
            difficulty_suffix(input.difficulty)
        ));
        keys.push(format!("jackets/{stem}.{ext}"));
    }
    keys.push(key.to_string());
    keys
}

pub(super) fn draw_result_jacket(kit: &CanvasKit<'_>, input: &ScoreInput) {
    if input.song_id.is_empty() {
        return;
    }
    for key in jacket_candidates(input) {
        if let Some(image) = image_of(kit, &key) {
            let (iw, ih) = image_size(&image);
            if iw <= 0.0 || ih <= 0.0 {
                return;
            }
            blit(kit, &image, None, crect(30.0, 452.93, 375.0, 375.0), 255);
            return;
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct GaugeLayer {
    pub(super) file: &'static str,
    pub(super) multiply: bool,
}

const fn overlay_layer(file: &'static str) -> GaugeLayer {
    GaugeLayer {
        file,
        multiply: false,
    }
}

const fn multiply_layer(file: &'static str) -> GaugeLayer {
    GaugeLayer {
        file,
        multiply: true,
    }
}

#[derive(Debug, Clone)]
pub(super) struct GaugeSkin {
    pub(super) bar: &'static str,
    pub(super) bar_clear: &'static str,
    pub(super) base: Vec<GaugeLayer>,
    pub(super) overlay: Vec<GaugeLayer>,
    pub(super) top: &'static str,
    pub(super) grid: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GaugeKind {
    Chuni,
    Saya2,
    Tempest { cleared: bool },
    Fatalis,
    Insight,
    Nell,
    Overflow,
    Grade,
    Easy,
    Hard,
    Normal,
}

impl GaugeKind {
    fn of(clear_type: Option<i32>, modifier: Option<i32>, char_id: Option<i32>) -> Self {
        let cleared = clear_type.is_some_and(|value| value != 0);
        let kind = clear_type.unwrap_or(0);
        let gauge = modifier.unwrap_or(match kind {
            4 => 1,
            5 => 2,
            _ => 0,
        });
        match char_id.unwrap_or(-1) {
            24 if cleared && gauge == 2 => Self::Hard,
            24 => Self::Chuni,
            23 => Self::Saya2,
            35 => Self::Tempest { cleared },
            55 => Self::Fatalis,
            98 => Self::Insight,
            78 => Self::Nell,
            15 => Self::Overflow,
            34 => Self::Grade,
            _ if gauge == 1 => Self::Easy,
            _ if gauge == 2 => Self::Hard,
            _ => Self::Normal,
        }
    }

    fn skin(self) -> GaugeSkin {
        let base_skin = |bar: &'static str, bar_clear: &'static str| GaugeSkin {
            bar,
            bar_clear,
            base: Vec::new(),
            overlay: Vec::new(),
            top: "base/hp_top.png",
            grid: "base/hp_grid.png",
        };
        match self {
            Self::Chuni => base_skin(
                "char/chuni/hp_bar_chuni.png",
                "char/chuni/hp_bar_chuni_clear.png",
            ),
            Self::Saya2 => GaugeSkin {
                bar: "char/saya2/hp_bar_saya2_lv1.png",
                bar_clear: "",
                base: vec![multiply_layer("char/saya2/hp_bar_saya2_base.png")],
                overlay: vec![overlay_layer("char/saya2/hp_bar_saya2_overlay.png")],
                top: "base/hp_top.png",
                grid: "base/hp_grid.png",
            },
            Self::Tempest { cleared } => GaugeSkin {
                bar: if cleared {
                    "char/tempest/hp_bar_tempest_up.png"
                } else {
                    "char/tempest/hp_bar_tempest_down.png"
                },
                bar_clear: "",
                base: Vec::new(),
                overlay: Vec::new(),
                top: "base/hp_top_red.png",
                grid: "base/hp_grid.png",
            },
            Self::Fatalis => GaugeSkin {
                bar: "char/fatalis/hp_bar_fatalis_overlay.png",
                bar_clear: "",
                base: Vec::new(),
                overlay: vec![overlay_layer("char/fatalis/hp_bar_fatalis_missing.png")],
                top: "base/hp_top.png",
                grid: "char/fatalis/hp_bar_fatalis_grid.png",
            },
            Self::Insight => GaugeSkin {
                bar: "char/insight/hp-insight.png",
                bar_clear: "",
                base: Vec::new(),
                overlay: vec![overlay_layer("char/insight/hp-insight-hard.png")],
                top: "base/hp_top.png",
                grid: "base/hp_grid.png",
            },
            Self::Nell => GaugeSkin {
                bar: "base/hp_bar.png",
                bar_clear: "base/hp_bar_clear.png",
                base: Vec::new(),
                overlay: vec![overlay_layer("char/nell/hp_bar_limit_cover_nell.png")],
                top: "base/hp_top.png",
                grid: "base/hp_grid.png",
            },
            Self::Overflow => base_skin(
                "gauge/hp_bar_overflow.png",
                "gauge/hp_bar_overflow_clear.png",
            ),
            Self::Grade => base_skin("gauge/hp_bar_grade.png", ""),
            Self::Easy => base_skin("gauge/hp_bar_easy.png", "gauge/hp_bar_easy_clear.png"),
            Self::Hard => GaugeSkin {
                bar: "gauge/hp_bar_hard.png",
                bar_clear: "",
                base: Vec::new(),
                overlay: Vec::new(),
                top: "base/hp_top_red.png",
                grid: "base/hp_grid.png",
            },
            Self::Normal => base_skin("base/hp_bar.png", "base/hp_bar_clear.png"),
        }
    }
}

pub(super) fn gauge_skin_of(
    clear_type: Option<i32>,
    modifier: Option<i32>,
    char_id: Option<i32>,
) -> GaugeSkin {
    GaugeKind::of(clear_type, modifier, char_id).skin()
}

fn gauge_key(name: &str) -> String {
    format!("{GAUGE_DIR}/{name}")
}

pub(super) fn gauge_scale_of(th: f64) -> f64 {
    if th <= 487.0 {
        GAUGE_H / 487.0
    } else {
        GAUGE_H / th
    }
}

pub(super) fn gauge_body_fit(th: f64) -> Rect {
    crect(GAUGE_X, GAUGE_TOP_Y, GAUGE_W, th * gauge_scale_of(th))
}

fn gauge_art_size(kit: &CanvasKit<'_>, file: &str) -> (f64, f64) {
    image_of(kit, &gauge_key(file))
        .map(|image| image_size(&image))
        .unwrap_or((39.0, 487.0))
}

pub(super) fn gauge_layer_src(file: &str) -> Option<Rect> {
    let (left, top, right, bottom) = match file {
        "char/saya2/hp_bar_saya2_overlay.png" => (2.0, 0.0, 74.0, 738.0),
        "char/fatalis/hp_bar_fatalis_overlay.png" => (5.0, 0.0, 71.0, 489.0),
        "char/fatalis/hp_bar_fatalis_grid.png" => (18.0, 0.0, 58.0, 489.0),
        "char/nell/hp_bar_limit_cover_nell.png" => (2.0, 0.0, 76.0, 738.0),
        _ => return None,
    };
    Some(ltrb(left, top, right, bottom))
}

fn paste_gauge(kit: &CanvasKit<'_>, layer: GaugeLayer, area: Rect, alpha: u8) {
    let Some(image) = image_of(kit, &gauge_key(layer.file)) else {
        return;
    };
    let src = gauge_layer_src(layer.file);
    if layer.multiply {
        kit.layer(area, 1.0, BlendMode::Multiply, |inner: &CanvasKit<'_>| {
            blit(inner, &image, src, area, alpha);
        });
        return;
    }
    blit(kit, &image, src, area, alpha);
}

pub(super) fn gauge_label_y(ratio: f64) -> f64 {
    let rise = ratio.clamp(0.0, 1.0) * GAUGE_H + GAUGE_LABEL_RISE;
    GAUGE_TOP_Y - GAUGE_H + rise.min(GAUGE_H - GAUGE_LABEL_TOP_GAP)
}

fn draw_gauge_label(kit: &CanvasKit<'_>, text: &str, ink: Color, center_y: f64) {
    let style = font_number(19.0);
    let cx = dr(GAUGE_X + GAUGE_W / 2.0);
    let base = dqy(center_y) + ascent_half(kit, &style);
    let x = cx - width(kit, &style, text) / 2.0;
    draw(kit, &style, text, x + dr(1.0), base + dr(1.0), INK_TOP);
    draw(kit, &style, text, x, base, ink);
}

fn draw_gauge_base(kit: &CanvasKit<'_>) {
    let Some(image) = image_of(kit, &gauge_key("base/hp_base.png")) else {
        return;
    };
    let (left, top, right, bottom) = GAUGE_BASE_SRC;
    blit(
        kit,
        &image,
        Some(ltrb(left, top, right, bottom)),
        gauge_body_fit(GAUGE_ART_H),
        255,
    );
}

fn draw_gauge_glow(kit: &CanvasKit<'_>) {
    let Some(image) = image_of(kit, &gauge_key("base/hp_glow.png")) else {
        return;
    };
    blit(
        kit,
        &image,
        None,
        gauge_body_fit(486.0),
        GAUGE_GLOW_ALPHA,
    );
}

fn gauge_top_of(skin_top: &'static str, state: LampState) -> &'static str {
    match state {
        LampState::TrackLost => "base/hp_top_red.png",
        LampState::Cleared | LampState::Unknown => skin_top,
    }
}

pub(super) fn gauge_fill_of(area: Rect, ratio: f64) -> Rect {
    let ratio = ratio.clamp(0.0, 1.0) as f32;
    let height = area.height() * ratio;
    ltrb(area.left(), area.bottom() - height, area.right(), area.bottom())
}

fn draw_gauge_fill(kit: &CanvasKit<'_>, skin: &GaugeSkin, ratio: f64) {
    let bar = if skin.bar_clear.is_empty() {
        skin.bar
    } else {
        skin.bar_clear
    };
    if bar.is_empty() {
        return;
    }
    let (_, th) = gauge_art_size(kit, bar);
    let Some(image) = image_of(kit, &gauge_key(bar)) else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let ratio = ratio.clamp(0.0, 1.0);
    let area = gauge_fill_of(gauge_body_fit(th), ratio);
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    let crop = (ih * ratio) as f32;
    let src = ltrb(0.0, ih as f32 - crop, iw as f32, ih as f32);
    blit(kit, &image, Some(src), area, 255);
}

fn draw_gauge_top(kit: &CanvasKit<'_>, file: &'static str, ratio: f64) {
    let Some(image) = image_of(kit, &gauge_key(file)) else {
        return;
    };
    let (_, th) = image_size(&image);
    if th <= 0.0 {
        return;
    }
    let band = gauge_body_fit(th);
    let surface = gauge_fill_of(gauge_body_fit(GAUGE_ART_H), ratio).top();
    let visible = (surface - band.top()).clamp(0.0, band.height());
    if visible <= 0.0 {
        return;
    }
    let crop = th as f32 * visible / band.height();
    let dst = ltrb(band.left(), band.top(), band.right(), band.top() + visible);
    blit_filtered(
        kit,
        &image,
        Some(ltrb(0.0, 0.0, image.width() as f32, crop)),
        dst,
        GAUGE_LAYER_ALPHA,
        gauge_top_filter(),
    );
}

fn gauge_top_filter() -> Option<ColorFilter> {
    let tint = GAUGE_TOP_TINT;
    let matrix: [f32; 20] = [
        tint.r as f32 / 255.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        tint.g as f32 / 255.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        tint.b as f32 / 255.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ];
    Some(color_filters::matrix_row_major(&matrix, None))
}

pub(super) fn gauge_label_text(input: &ScoreInput, ratio: f64) -> Option<String> {
    match (input.health, input.lamp_state()) {
        (Some(health), _) => Some(health.to_string()),
        (None, LampState::Cleared) => Some(format!("{}", (ratio * 100.0).round() as i64)),
        (None, LampState::TrackLost) => Some(String::from("0")),
        (None, LampState::Unknown) => None,
    }
}

pub(super) fn draw_result_gauge(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let state = input.lamp_state();
    let ratio = input.recall_ratio();
    let skin = gauge_skin_of(input.clear_type, input.modifier, input.char_id());
    draw_gauge_base(kit);
    for layer in &skin.base {
        let (_, th) = gauge_art_size(kit, layer.file);
        paste_gauge(kit, *layer, gauge_body_fit(th), 255);
    }
    draw_gauge_fill(kit, &skin, ratio);
    for layer in &skin.overlay {
        let (_, th) = gauge_art_size(kit, layer.file);
        paste_gauge(kit, *layer, gauge_body_fit(th), 255);
    }
    draw_gauge_glow(kit);
    draw_gauge_top(kit, gauge_top_of(skin.top, state), ratio);
    let grid = if skin.grid.is_empty() {
        "base/hp_grid.png"
    } else {
        skin.grid
    };
    let (_, grid_h) = gauge_art_size(kit, grid);
    paste_gauge(
        kit,
        GaugeLayer {
            file: grid,
            multiply: false,
        },
        gauge_body_fit(grid_h),
        GAUGE_LAYER_ALPHA,
    );
    if let Some(text) = gauge_label_text(input, ratio) {
        draw_gauge_label(kit, &text, WHITE, gauge_label_y(ratio));
    }
}

pub(super) fn draw_result_score(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let style = font_score(58.0);
    put_center_base(
        kit,
        &style,
        &score_text(input.score),
        dr(640.0),
        dqy(390.0),
        WHITE,
    );
}

pub(super) fn draw_result_grade(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let Some(image) = image_of(kit, grade_asset(input.grade)) else {
        return;
    };
    let (iw, ih) = image_size(&image);
    if iw <= 0.0 || ih <= 0.0 {
        return;
    }
    let target_h = 100.0;
    let w = target_h * iw / ih;
    blit(kit, &image, None, ccenter(640.0, 278.55, w, target_h), 255);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() < 0.01
    }

    fn same(left: Rect, right: Rect) -> bool {
        close(left.left(), right.left())
            && close(left.top(), right.top())
            && close(left.right(), right.right())
            && close(left.bottom(), right.bottom())
    }

    #[test]
    fn case_254_gauge_fill_of_clips_the_bar_from_the_bottom() {
        let full = gauge_body_fit(487.0);
        assert!(same(gauge_fill_of(full, 1.0), full), "ratio 1 就是整条");
        let half = gauge_fill_of(full, 0.5);
        assert!(close(half.height(), full.height() / 2.0), "比例只压高度");
        assert!(close(half.bottom(), full.bottom()), "底边不动, 从底部往上填");
        assert!(close(half.top(), full.bottom() - full.height() / 2.0));
        assert!(close(half.left(), full.left()) && close(half.right(), full.right()));
        assert!(close(gauge_fill_of(full, 0.0).height(), 0.0), "ratio 0 是空条");
        assert!(same(gauge_fill_of(full, 1.4), full), "越界向上夹到 1");
        let empty = gauge_fill_of(full, -0.3);
        assert!(close(empty.height(), 0.0), "越界向下夹到 0");
        assert!(close(empty.top(), full.bottom()) && close(empty.bottom(), full.bottom()));
    }
}

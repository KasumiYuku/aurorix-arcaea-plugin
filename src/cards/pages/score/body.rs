use super::*;

use aurorix_render::skia_safe::BlendMode;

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

pub(super) fn gauge_skin_of(clear_type: Option<i32>, char_id: Option<i32>) -> GaugeSkin {
    let cleared = clear_type.is_some_and(|value| value != 0);
    let kind = clear_type.unwrap_or(0);
    let base_skin = |bar: &'static str, bar_clear: &'static str| GaugeSkin {
        bar,
        bar_clear,
        base: Vec::new(),
        overlay: Vec::new(),
        top: "base/hp_top.png",
        grid: "base/hp_grid.png",
    };
    match char_id.unwrap_or(-1) {
        24 => {
            if cleared && kind == 5 {
                return GaugeSkin {
                    bar: "gauge/hp_bar_hard.png",
                    bar_clear: "",
                    base: Vec::new(),
                    overlay: Vec::new(),
                    top: "base/hp_top_red.png",
                    grid: "base/hp_grid.png",
                };
            }
            base_skin(
                "char/chuni/hp_bar_chuni.png",
                "char/chuni/hp_bar_chuni_clear.png",
            )
        }
        23 => GaugeSkin {
            bar: "char/saya2/hp_bar_saya2_lv1.png",
            bar_clear: "",
            base: vec![multiply_layer("char/saya2/hp_bar_saya2_base.png")],
            overlay: vec![overlay_layer("char/saya2/hp_bar_saya2_overlay.png")],
            top: "base/hp_top.png",
            grid: "base/hp_grid.png",
        },
        35 => GaugeSkin {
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
        55 => GaugeSkin {
            bar: "char/fatalis/hp_bar_fatalis_overlay.png",
            bar_clear: "",
            base: Vec::new(),
            overlay: vec![overlay_layer("char/fatalis/hp_bar_fatalis_missing.png")],
            top: "base/hp_top.png",
            grid: "char/fatalis/hp_bar_fatalis_grid.png",
        },
        98 => GaugeSkin {
            bar: "char/insight/hp-insight.png",
            bar_clear: "",
            base: Vec::new(),
            overlay: vec![overlay_layer("char/insight/hp-insight-hard.png")],
            top: "base/hp_top.png",
            grid: "base/hp_grid.png",
        },
        78 => GaugeSkin {
            bar: "base/hp_bar.png",
            bar_clear: "base/hp_bar_clear.png",
            base: Vec::new(),
            overlay: vec![overlay_layer("char/nell/hp_bar_limit_cover_nell.png")],
            top: "base/hp_top.png",
            grid: "base/hp_grid.png",
        },
        15 => base_skin(
            "gauge/hp_bar_overflow.png",
            "gauge/hp_bar_overflow_clear.png",
        ),
        34 => base_skin("gauge/hp_bar_grade.png", ""),
        _ => match kind {
            4 => base_skin("gauge/hp_bar_easy.png", "gauge/hp_bar_easy_clear.png"),
            5 => GaugeSkin {
                bar: "gauge/hp_bar_hard.png",
                bar_clear: "",
                base: Vec::new(),
                overlay: Vec::new(),
                top: "base/hp_top_red.png",
                grid: "base/hp_grid.png",
            },
            _ => base_skin("base/hp_bar.png", "base/hp_bar_clear.png"),
        },
    }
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

pub(super) fn gauge_fit(tw: f64, th: f64) -> Rect {
    let scale = gauge_scale_of(th);
    let w = tw * scale;
    let h = th * scale;
    let cx = GAUGE_X + GAUGE_W / 2.0;
    let cy = GAUGE_TOP_Y - GAUGE_H / 2.0;
    crect(cx - w / 2.0, cy + h / 2.0, w, h)
}

pub(super) fn gauge_body_fit(th: f64) -> Rect {
    crect(GAUGE_X, GAUGE_TOP_Y, GAUGE_W, th * gauge_scale_of(th))
}

pub(super) fn gauge_top_band(tw: f64, th: f64) -> Rect {
    let scale = gauge_scale_of(th);
    let w = tw * scale;
    crect(
        GAUGE_X + GAUGE_W / 2.0 - w / 2.0,
        GAUGE_TOP_Y,
        w,
        th * scale,
    )
}

fn gauge_art_size(kit: &CanvasKit<'_>, file: &str) -> (f64, f64) {
    image_of(kit, &gauge_key(file))
        .map(|image| image_size(&image))
        .unwrap_or((39.0, 487.0))
}

fn paste_gauge(kit: &CanvasKit<'_>, layer: GaugeLayer, area: Rect) {
    let Some(image) = image_of(kit, &gauge_key(layer.file)) else {
        return;
    };
    if layer.multiply {
        kit.layer(area, 1.0, BlendMode::Multiply, |inner: &CanvasKit<'_>| {
            blit(inner, &image, None, area, 255);
        });
        return;
    }
    blit(kit, &image, None, area, 255);
}

fn draw_gauge_label(kit: &CanvasKit<'_>, text: &str) {
    let style = font_number(19.0);
    let cx = dr(GAUGE_X + GAUGE_W / 2.0);
    let base = dqy(GAUGE_TOP_Y) + dr(8.0) + ascent_half(kit, &style);
    let x = cx - width(kit, &style, text) / 2.0;
    draw(kit, &style, text, x + dr(1.0), base + dr(1.0), INK_TOP);
    draw(kit, &style, text, x, base, WHITE);
}

pub(super) fn draw_result_gauge(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let cleared = input.cleared();
    let skin = gauge_skin_of(input.clear_type, input.char_id());
    if cleared {
        let bar = if skin.bar_clear.is_empty() {
            skin.bar
        } else {
            skin.bar_clear
        };
        if !bar.is_empty() {
            let (_, th) = gauge_art_size(kit, bar);
            if let Some(image) = image_of(kit, &gauge_key(bar)) {
                blit(
                    kit,
                    &image,
                    None,
                    gauge_body_fit(th),
                    (GAUGE_BAR_OPACITY * 255.0).round() as u8,
                );
            }
        }
    }
    for layer in &skin.base {
        let (tw, th) = gauge_art_size(kit, layer.file);
        let area = gauge_fit(tw, th);
        paste_gauge(kit, *layer, area);
    }
    for layer in &skin.overlay {
        let (tw, th) = gauge_art_size(kit, layer.file);
        let area = gauge_fit(tw, th);
        paste_gauge(kit, *layer, area);
    }
    let grid = if skin.grid.is_empty() {
        "base/hp_grid.png"
    } else {
        skin.grid
    };
    let (tw, th) = gauge_art_size(kit, grid);
    let area = gauge_top_band(tw, th);
    paste_gauge(
        kit,
        GaugeLayer {
            file: grid,
            multiply: false,
        },
        area,
    );
    let _ = skin.top;
    if cleared {
        draw_gauge_label(kit, "100");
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

pub(super) fn draw_result_loss(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let Some(loss) = input.loss else {
        return;
    };
    let label = font_text(19.0);
    let value = font_score(24.0);
    let text = format!("{loss:.4}");
    let gap = dr(14.0);
    let value_w = width(kit, &value, &text);
    let label_w = width(kit, &label, "LOSS SCORE");
    let left = dr(640.0) - (label_w + gap + value_w) / 2.0;
    put_left(kit, &label, "LOSS SCORE", left, dvy(486.0), WHITE);
    put_left(
        kit,
        &value,
        &text,
        left + label_w + gap,
        dvy(486.0),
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

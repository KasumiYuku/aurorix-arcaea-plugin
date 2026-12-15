use std::sync::OnceLock;

use aurorix_fx::{fragment_center, EnginePool, Plate, Recipe, Stage};
use aurorix_plugin::RenderCard;
use aurorix_render::skia_safe::canvas::SrcRectConstraint;
use aurorix_render::skia_safe::image::CachingHint;
use aurorix_render::skia_safe::{
    images, surfaces, AlphaType, ColorType, Data, Image, ImageInfo, Paint, Rect,
};
use aurorix_render::{CanvasKit, Color, RenderRequest};

use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::Song;

pub const GUESS_BASE_W: f64 = 660.0;

pub const GUESS_BASE_H: f64 = 898.0;

pub const GUESS_BASE_PAD: f64 = 56.0;

pub const GUESS_SHRINK: f64 = 0.8;

pub const GUESS_TITLE_SIZE: f64 = 40.0;

pub const GUESS_CODE_SIZE: f64 = 26.0;

pub const GUESS_TITLE_BASE: f64 = 98.0;

pub const GUESS_CODE_BASE: f64 = 90.0;

pub const GUESS_IMAGE_TOP: f64 = 168.0;

pub const GUESS_GROUND_TOP: Color = Color::new(0x0B, 0x10, 0x1C, 0xFF);

pub const GUESS_GROUND_BOTTOM: Color = Color::new(0x04, 0x06, 0x0C, 0xFF);

pub const GUESS_COVER_FALLBACK: Color = Color::new(30, 35, 58, 255);

pub const COL_HAIRLINE: Color = Color::new(128, 152, 210, 46);

pub const COL_ACCENT_PURPLE: Color = Color::new(176, 152, 240, 255);

pub const COL_TEXT_MAIN: Color = Color::new(246, 249, 255, 255);

pub const FRAME_DIM: Color = Color::new(4, 5, 10, 120);

pub const GUESS_TITLE: &str = "Archive";

pub const GUESS_SCALE: f64 = 1.4;

pub const GUESS_SPRITE_SCALE: f32 = 1.5;

pub const GUESS_QUALITY: u8 = 90;

pub fn sx(value: i32) -> i32 {
    (value as f64 * GUESS_SCALE).round() as i32
}

pub fn sxr(value: f64) -> i32 {
    sx(value.round() as i32)
}

pub fn sf(value: f64) -> f32 {
    (value * GUESS_SCALE) as f32
}

pub fn canvas_w() -> i32 {
    sxr(GUESS_BASE_W)
}

pub fn canvas_h() -> i32 {
    sxr(GUESS_BASE_H)
}

pub fn out_w() -> i32 {
    (canvas_w() as f64 * GUESS_SHRINK + 0.5) as i32
}

pub fn out_h() -> i32 {
    (canvas_h() as f64 * GUESS_SHRINK + 0.5) as i32
}

pub fn title_base() -> i32 {
    sxr(GUESS_TITLE_BASE)
}

pub fn code_base() -> i32 {
    sxr(GUESS_CODE_BASE)
}

pub fn image_rect() -> Rect {
    let pad = sxr(GUESS_BASE_PAD);
    let side = sxr(GUESS_BASE_W - 2.0 * GUESS_BASE_PAD);
    let top = sxr(GUESS_IMAGE_TOP);
    Rect::from_ltrb(
        pad as f32,
        top as f32,
        (pad + side) as f32,
        (top + side) as f32,
    )
}

pub fn engine_pool() -> &'static EnginePool {
    static POOL: OnceLock<EnginePool> = OnceLock::new();
    POOL.get_or_init(EnginePool::new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuessStage {
    Question,
    Answer,
}

impl GuessStage {
    pub fn is_answer(self) -> bool {
        matches!(self, GuessStage::Answer)
    }

    pub fn size(self) -> (i32, i32) {
        let _ = self;
        (out_w(), out_h())
    }
}

#[derive(Debug, Clone)]
pub struct GuessInput {
    pub stage: GuessStage,
    pub round: u32,
    pub song_id: String,
    pub title: String,
    pub artist: String,
    pub jacket: Option<String>,
    pub hints: Vec<String>,
    pub answer: String,
    pub correct: bool,
    pub cost: u32,
    pub theme: theme::Theme,
    pub footer_note: String,
    pub seed: Option<i64>,
    pub recipe: Recipe,
    pub fx: Stage,
    pub code: Option<String>,
}

impl GuessInput {
    pub fn new(stage: GuessStage) -> Self {
        Self {
            stage,
            round: 1,
            song_id: String::new(),
            title: String::new(),
            artist: String::new(),
            jacket: None,
            hints: Vec::new(),
            answer: String::new(),
            correct: false,
            cost: 0,
            theme: theme::Theme::official(),
            footer_note: String::new(),
            seed: None,
            recipe: Recipe::default(),
            fx: Stage::default(),
            code: None,
        }
    }

    pub fn question() -> Self {
        GuessInput::new(GuessStage::Question)
    }

    pub fn answer() -> Self {
        GuessInput::new(GuessStage::Answer)
    }

    pub fn of(song: &Song, stage: GuessStage) -> Self {
        let mut input = GuessInput::new(stage);
        input.song_id = song.id.clone();
        input.title = song.title.clone();
        input.artist = song.artist.clone();
        if !song.id.trim().is_empty() {
            input.jacket = Some(format!("jackets/{}.jpg", song.id));
        }
        input
    }

    pub fn with_round(mut self, round: u32) -> Self {
        self.round = round.max(1);
        self
    }

    pub fn with_song(mut self, song_id: impl Into<String>) -> Self {
        self.song_id = song_id.into();
        self
    }

    pub fn with_jacket(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.jacket = (!key.trim().is_empty()).then_some(key);
        self
    }

    pub fn without_jacket(mut self) -> Self {
        self.jacket = None;
        self
    }

    pub fn with_hints(mut self, hints: &[&str]) -> Self {
        self.hints = hints.iter().map(|hint| hint.to_string()).collect();
        self
    }

    pub fn with_answer(mut self, answer: impl Into<String>, correct: bool) -> Self {
        self.answer = answer.into();
        self.correct = correct;
        self
    }

    pub fn with_seed(mut self, seed: i64) -> Self {
        self.seed = Some(seed);
        self
    }

    pub fn with_recipe(mut self, recipe: Recipe) -> Self {
        self.recipe = recipe;
        self
    }

    pub fn with_fx(mut self, fx: Stage) -> Self {
        self.fx = fx;
        self
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn with_theme(mut self, theme_value: theme::Theme) -> Self {
        self.theme = theme_value;
        self
    }

    pub fn with_footer(mut self, note: impl Into<String>) -> Self {
        self.footer_note = note.into();
        self
    }

    pub fn final_frame(&self) -> bool {
        self.stage.is_answer()
    }

    pub fn seed_value(&self) -> i64 {
        match self.seed {
            Some(seed) => seed,
            None => i64::from(self.round) * 0x9E37_79B9,
        }
    }

    pub fn code_text(&self) -> String {
        if let Some(code) = self.code.as_deref() {
            let trimmed = code.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        format!("{:06X}", (self.seed_value() as u64 & 0x00FF_FFFF) as u32)
    }

    pub fn jacket_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        if let Some(key) = self.jacket.as_deref() {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                keys.push(trimmed.to_string());
            }
        }
        let id = self.song_id.trim();
        if !id.is_empty() {
            for key in [
                format!("jackets/{id}.jpg"),
                format!("jacket_thumbs/{id}.jpg"),
            ] {
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        keys
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GuessWindow {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

pub fn guess_window(frame: Rect, seed: i64, reveal: f64) -> Option<GuessWindow> {
    if reveal <= 0.0 || reveal >= 1.0 || frame.width() <= 0.0 || frame.height() <= 0.0 {
        return None;
    }
    let (cx, cy) = fragment_center(seed as u64);
    let left = (cx - reveal / 2.0).clamp(0.0, 1.0 - reveal);
    let top = (cy - reveal / 2.0).clamp(0.0, 1.0 - reveal);
    let dw = f64::from(frame.width());
    let dh = f64::from(frame.height());
    let x0 = frame.left() + (left * dw).trunc() as f32;
    let y0 = frame.top() + (top * dh).trunc() as f32;
    let x1 = frame.left() + ((left + reveal) * dw).trunc() as f32;
    let y1 = frame.top() + ((top + reveal) * dh).trunc() as f32;
    if x1 - x0 < 12.0 || y1 - y0 < 12.0 {
        return None;
    }
    Some(GuessWindow { x0, y0, x1, y1 })
}

fn read_plate(image: &Image, w: usize, h: usize) -> Option<Plate> {
    if w == 0 || h == 0 {
        return None;
    }
    let info = ImageInfo::new(
        (w as i32, h as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let row = w * 4;
    let mut px = vec![0_u8; row * h];
    if !image.read_pixels(&info, &mut px, row, (0, 0), CachingHint::Allow) {
        return None;
    }
    Some(Plate::from_rgba(w, h, px))
}

fn cover_plate(kit: &CanvasKit<'_>, keys: &[String], w: usize, h: usize) -> Option<Plate> {
    if w == 0 || h == 0 {
        return None;
    }
    for key in keys {
        let Ok(texture) = kit.asset(key) else {
            continue;
        };
        let Some(image) = texture.image() else {
            continue;
        };
        if image.width() <= 0 || image.height() <= 0 {
            continue;
        }
        let mut surface = surfaces::raster_n32_premul((w as i32, h as i32))?;
        {
            let canvas = surface.canvas();
            canvas.clear(GUESS_GROUND_TOP.to_skia());
            let dest = Rect::from_xywh(0.0, 0.0, w as f32, h as f32);
            let source = aurorix_render::cover_source_rect(image, dest);
            let sampling = aurorix_render::sampling_for((source.width(), source.height()), dest);
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            canvas.draw_image_rect_with_sampling_options(
                image,
                Some((&source, SrcRectConstraint::Fast)),
                dest,
                sampling,
                &paint,
            );
        }
        let snapshot = surface.image_snapshot();
        if let Some(plate) = read_plate(&snapshot, w, h) {
            return Some(plate);
        }
    }
    None
}

fn guess_art(kit: &CanvasKit<'_>, input: &GuessInput, frame: Rect) -> Option<Plate> {
    let w = frame.width().max(1.0) as usize;
    let h = frame.height().max(1.0) as usize;
    cover_plate(kit, &input.jacket_keys(), w, h)
}

fn draw_plate(kit: &CanvasKit<'_>, plate: &Plate, frame: Rect) {
    if plate.w == 0 || plate.h == 0 {
        return;
    }
    let info = ImageInfo::new(
        (plate.w as i32, plate.h as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    let Some(image) = images::raster_from_data(&info, Data::new_copy(&plate.px), plate.w * 4) else {
        return;
    };
    kit.image_rect(&image, frame);
}

pub fn stage_of(seed: i64, step: usize) -> Stage {
    aurorix_fx::stage_with(aurorix_fx::Curve::ARCAEA, seed as u64, step)
}

pub fn request(input: &GuessInput) -> RenderRequest {
    let (width, height) = input.stage.size();
    crate::cards::harness::card_request(width, height)
        .with_scale(GUESS_SPRITE_SCALE)
        .with_quality(GUESS_QUALITY)
}

pub fn card(input: GuessInput) -> RenderCard {
    let request = request(&input);
    let cache_key = crate::cards::memo::fingerprint("guess", &input);
    RenderCard::new(request, "guess.jpg", move |kit| paint(kit, &input)).with_cache_key(cache_key)
}

pub fn paint(kit: &CanvasKit<'_>, input: &GuessInput) {
    let canvas = kit.canvas();
    canvas.save();
    canvas.scale((GUESS_SHRINK as f32, GUESS_SHRINK as f32));
    paint_ground(kit, canvas_w() as f32, canvas_h() as f32);
    paint_puzzle(kit, input);
    paint_head(kit, input, canvas_w() as f32);
    canvas.restore();
}

fn paint_ground(kit: &CanvasKit<'_>, width: f32, height: f32) {
    let full = Rect::from_xywh(0.0, 0.0, width, height);
    kit.fill_rect(full, GUESS_GROUND_TOP);
    let _ = kit.fill_gradient(
        full,
        0.0,
        &aurorix_render::Gradient::Linear(aurorix_render::LinearGradient::vertical([
            aurorix_render::GradientStop::new(0.0, GUESS_GROUND_TOP),
            aurorix_render::GradientStop::new(1.0, GUESS_GROUND_BOTTOM),
        ])),
    );
}

fn fill_rect_in(kit: &CanvasKit<'_>, area: Rect, color: Color) {
    if area.width() <= 0.0 || area.height() <= 0.0 {
        return;
    }
    kit.fill_rect(area, color);
}

fn paint_puzzle(kit: &CanvasKit<'_>, input: &GuessInput) {
    let frame = image_rect();
    let art = guess_art(kit, input, frame);
    let drawn = art.is_some();
    match art {
        None => fill_rect_in(kit, frame, GUESS_COVER_FALLBACK),
        Some(art) => {
            let seed = input.seed_value() as u64;
            engine_pool().with(|engine| {
                let shown = if input.final_frame() {
                    engine.reveal(&art)
                } else {
                    engine.render(&art, &input.recipe, &input.fx, seed)
                };
                draw_plate(kit, shown, frame);
            });
        }
    }
    let edge = sx(2) as f32;
    fill_rect_in(
        kit,
        Rect::from_ltrb(
            frame.left() - edge,
            frame.top() - edge,
            frame.right() + edge,
            frame.top(),
        ),
        COL_HAIRLINE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(
            frame.left() - edge,
            frame.bottom(),
            frame.right() + edge,
            frame.bottom() + edge,
        ),
        COL_HAIRLINE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(
            frame.left() - edge,
            frame.top() - edge,
            frame.left(),
            frame.bottom() + edge,
        ),
        COL_HAIRLINE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(
            frame.right(),
            frame.top() - edge,
            frame.right() + edge,
            frame.bottom() + edge,
        ),
        COL_HAIRLINE,
    );
    if drawn {
        paint_frame(kit, input, frame);
    }
}

fn paint_frame(kit: &CanvasKit<'_>, input: &GuessInput, frame: Rect) {
    if !input.final_frame() {
        return;
    }
    let Some(window) = guess_window(frame, input.seed_value(), input.fx.zoom) else {
        return;
    };
    fill_rect_in(
        kit,
        Rect::from_ltrb(frame.left(), frame.top(), frame.right(), window.y0),
        FRAME_DIM,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(frame.left(), window.y1, frame.right(), frame.bottom()),
        FRAME_DIM,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(frame.left(), window.y0, window.x0, window.y1),
        FRAME_DIM,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(window.x1, window.y0, frame.right(), window.y1),
        FRAME_DIM,
    );
    let line = sx(8).max(6) as f32;
    fill_rect_in(
        kit,
        Rect::from_ltrb(window.x0, window.y0, window.x1, window.y0 + line),
        COL_ACCENT_PURPLE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(window.x0, window.y1 - line, window.x1, window.y1),
        COL_ACCENT_PURPLE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(window.x0, window.y0, window.x0 + line, window.y1),
        COL_ACCENT_PURPLE,
    );
    fill_rect_in(
        kit,
        Rect::from_ltrb(window.x1 - line, window.y0, window.x1, window.y1),
        COL_ACCENT_PURPLE,
    );
    let tick = sx(64).max(26) as f32;
    let thick = sx(22).max(10) as f32;
    let corners = [
        (window.x0, window.y0, 1.0f32, 1.0f32),
        (window.x1, window.y1, -1.0, -1.0),
        (window.x0, window.y1, 1.0, -1.0),
        (window.x1, window.y0, -1.0, 1.0),
    ];
    for (x, y, sx_dir, sy_dir) in corners {
        let a = Rect::from_ltrb(
            x.min(x + sx_dir * tick),
            y.min(y + sy_dir * thick),
            x.max(x + sx_dir * tick),
            y.max(y + sy_dir * thick),
        );
        let b = Rect::from_ltrb(
            x.min(x + sx_dir * thick),
            y.min(y + sy_dir * tick),
            x.max(x + sx_dir * thick),
            y.max(y + sy_dir * tick),
        );
        fill_rect_in(kit, a, COL_ACCENT_PURPLE);
        fill_rect_in(kit, b, COL_ACCENT_PURPLE);
    }
}

fn paint_head(kit: &CanvasKit<'_>, input: &GuessInput, width: f32) {
    let pad = sxr(GUESS_BASE_PAD) as f32;
    let title_style = theme::style(
        theme::FONT_DISPLAY,
        sf(GUESS_TITLE_SIZE).round() as u32,
        COL_TEXT_MAIN,
    );
    sketch::text_shadow_outlined(
        kit,
        &title_style,
        GUESS_TITLE,
        pad,
        title_base() as f32,
        COL_TEXT_MAIN,
    );
    let code = input.code_text();
    if code.is_empty() {
        return;
    }
    let code_style = theme::style(
        theme::FONT_NUMBER,
        sf(GUESS_CODE_SIZE).round() as u32,
        COL_ACCENT_PURPLE,
    );
    let code_w = sketch::text_width(kit, &code_style, &code);
    sketch::text_shadow_outlined(
        kit,
        &code_style,
        &code,
        width - pad - code_w,
        code_base() as f32,
        COL_ACCENT_PURPLE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(all(test, feature = "visual-tests"))]
    use crate::cards::harness::{self, Harness};

    #[cfg(all(test, feature = "visual-tests"))]
    const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

    fn sample(stage: GuessStage) -> GuessInput {
        let seed = 20251120_i64;
        GuessInput::new(stage)
            .with_song("acheron")
            .with_jacket("jackets/acheron.jpg")
            .with_round(3)
            .with_seed(seed)
            .with_recipe(aurorix_fx::compose(seed as u64))
            .with_fx(stage_of(seed, 6))
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn render(input: &GuessInput) -> Vec<u8> {
        let harness = Harness::new();
        let bytes = harness.render(request(input).with_scale(1.0), |kit| paint(kit, input));
        assert!(bytes.starts_with(&PNG_MAGIC), "必须输出 PNG");
        bytes
    }

    #[test]
    fn case_163() {
        assert_eq!((canvas_w(), canvas_h()), (924, 1257));
        assert_eq!((out_w(), out_h()), (739, 1006));
        assert_eq!(image_rect().left(), 78.0);
        assert_eq!(image_rect().top(), 235.0);
        assert_eq!(image_rect().width(), 767.0);
        assert_eq!(title_base(), 137);
        assert_eq!(code_base(), 126);
        assert_eq!(GuessStage::Question.size(), (739, 1006));
        assert_eq!(GuessStage::Answer.size(), (739, 1006));
        assert_eq!(request(&sample(GuessStage::Question)).format, aurorix_render::RenderFormat::Jpeg);
        assert_eq!(request(&sample(GuessStage::Question)).quality, GUESS_QUALITY);
    }

    #[test]
    fn case_164() {
        let frame = image_rect();
        let window = guess_window(frame, 20251120, 0.55).expect("必须有一次取景");
        assert!(window.x0 >= frame.left() && window.x1 <= frame.right());
        assert!(window.y0 >= frame.top() && window.y1 <= frame.bottom());
        assert!((window.x1 - window.x0 - frame.width() * 0.55).abs() <= 2.0);
        let same = guess_window(frame, 20251120, 0.55).expect("同种子必须同窗");
        assert_eq!(window, same);
        let other = guess_window(frame, 7, 0.55).expect("另一个种子也要有窗");
        assert_ne!(window, other, "换种子必须换窗口");
        assert!(guess_window(frame, 20251120, 1.0).is_none());
        assert!(guess_window(frame, 20251120, 0.0).is_none());
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_165() {
        let question = sample(GuessStage::Question);
        let bytes = render(&question);
        assert_eq!(
            harness::image_size(&bytes),
            Some((739, 1006)),
            "问句出图尺寸不对"
        );
        let pixels = harness::decode(&bytes).expect("解码谜面");
        let frame = image_rect();
        let shrink = GUESS_SHRINK as f32;
        let ink = pixels.ink_ratio(
            (frame.left() * shrink) as u32,
            (frame.top() * shrink) as u32,
            (frame.width() * shrink) as u32,
            (frame.height() * shrink) as u32,
            6,
        );
        assert!(ink > 0.05, "谜面必须有内容, 实际 {ink}");

        let seed = 20251120_i64;
        let build = |fx: Stage| {
            GuessInput::of(
                &Song::new(String::from("acheron"), String::from("Acheron")),
                GuessStage::Answer,
            )
            .with_jacket("jackets/acheron.jpg")
            .with_round(3)
            .with_seed(seed)
            .with_recipe(aurorix_fx::compose(seed as u64))
            .with_fx(fx)
        };
        let bare = harness::decode(&render(&build(Stage {
            zoom: 1.0,
            ..Stage::default()
        })))
        .expect("解码无帘");
        let veiled = harness::decode(&render(&build(Stage {
            zoom: 0.55,
            ..Stage::default()
        })))
        .expect("解码取景");
        let window = guess_window(frame, seed, 0.55).expect("取景框");
        let scale = GUESS_SHRINK as f32;
        let width = (frame.width() * scale) as u32;
        let height = (frame.height() * scale) as u32;
        let left = (frame.left() * scale) as u32;
        let top = (frame.top() * scale) as u32;
        let mut in_bare = 0_u64;
        let mut in_veiled = 0_u64;
        let mut out_bare = 0_u64;
        let mut out_veiled = 0_u64;
        for x in left..left + width {
            for y in top..top + height {
                let cx = x as f32 / scale;
                let cy = y as f32 / scale;
                let inside =
                    cx >= window.x0 && cx <= window.x1 && cy >= window.y0 && cy <= window.y1;
                let sum = |pixels: &harness::Pixels| {
                    let c = pixels.at(x, y);
                    u64::from(c[0]) + u64::from(c[1]) + u64::from(c[2])
                };
                if inside {
                    in_bare += sum(&bare);
                    in_veiled += sum(&veiled);
                } else {
                    out_bare += sum(&bare);
                    out_veiled += sum(&veiled);
                }
            }
        }
        assert!(out_bare > 0 && in_bare > 0, "取景框内外都要有内容");
        let outside = out_veiled as f64 / out_bare as f64;
        let inside = in_veiled as f64 / in_bare as f64;
        assert!(
            (0.45..=0.62).contains(&outside),
            "框外必须压到约五成亮度, 实际 {outside}"
        );
        assert!(
            (0.98..=1.20).contains(&inside),
            "框内不许被暗幕压暗, 实际 {inside}"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_166() {
        let input = sample(GuessStage::Question).without_jacket().with_song("");
        let bytes = render(&input);
        let pixels = harness::decode(&bytes).expect("解码无曲绘谜面");
        assert!(!pixels.blank(), "占位谜面不能是纯色");
        let frame = image_rect();
        let [r, g, b, _] = pixels.at(frame.left() as u32 + 4, frame.top() as u32 + 4);
        assert_eq!(
            (r, g, b),
            (
                GUESS_COVER_FALLBACK.r,
                GUESS_COVER_FALLBACK.g,
                GUESS_COVER_FALLBACK.b
            ),
            "缺曲绘必须铺占位色"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_167() {
        let input = GuessInput::question().with_seed(0x123456);
        assert_eq!(input.code_text(), "123456");
        let named = input.clone().with_code("ROUND 03");
        assert_eq!(named.code_text(), "ROUND 03");
        assert!(render(&named).starts_with(&PNG_MAGIC));
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_168() {
        let seed = 0x5EED_u64;
        let opening = stage_of(seed as i64, 1);
        let closing = stage_of(seed as i64, aurorix_fx::STEPS);
        let input = |fx: Stage| {
            GuessInput::question()
                .with_song("acheron")
                .with_seed(seed as i64)
                .with_recipe(aurorix_fx::compose(seed))
                .with_fx(fx)
        };
        assert!((0.26..=0.26).contains(&opening.zoom), "{}", opening.zoom);
        assert!(!closing.is_clean(), "末步不许送出完整原画");
        let first = render(&input(opening));
        let last = render(&input(closing));
        assert_ne!(first, last, "时间轴必须真的在变");
        let reveal = render(&input(aurorix_fx::reveal(aurorix_fx::STEPS)));
        assert_ne!(last, reveal, "揭晓必须与末步不同");
        assert!(aurorix_fx::reveal(aurorix_fx::STEPS).is_clean());
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn bench_once(
        harness: &Harness,
        input: &GuessInput,
    ) -> (f64, usize) {
        let request = request(input);
        let start = std::time::Instant::now();
        let out = harness
            .context()
            .draw(request, |canvas, kit_context| {
                let kit = aurorix_render::CanvasKit::with_chain(
                    canvas,
                    kit_context,
                    crate::cards::theme::chain(),
                );
                paint(&kit, input);
            })
            .expect("渲染失败");
        (start.elapsed().as_secs_f64() * 1000.0, out.len())
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn bench_end_to_end() {
        let harness = Harness::new();
        let seed = 2025_1120_i64;
        let recipe = aurorix_fx::compose(seed as u64);
        let build = |stage, fx: Stage| {
            GuessInput::of(
                &Song::new(String::from("acheron"), String::from("Acheron")),
                stage,
            )
            .with_jacket("jackets/acheron.jpg")
            .with_round(3)
            .with_seed(seed)
            .with_recipe(recipe)
            .with_fx(fx)
            .with_code("1A2B3C")
        };
        let warm = build(GuessStage::Question, stage_of(seed, 1));
        let _ = bench_once(&harness, &warm);
        let mut frames = Vec::new();
        let mut bytes = 0;
        for step in 1..=aurorix_fx::STEPS {
            let input = build(
                GuessStage::Question,
                stage_of(seed, step),
            );
            let (ms, size) = bench_once(&harness, &input);
            println!("step {step:02}: {ms:7.1} ms  {:5} KB", size / 1024);
            frames.push(ms);
            bytes = size;
        }
        let reveal = build(
            GuessStage::Answer,
            aurorix_fx::reveal(aurorix_fx::STEPS),
        );
        let (reveal_ms, reveal_bytes) = bench_once(&harness, &reveal);
        let mut sorted = frames.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let total: f64 = frames.iter().sum();
        println!(
            "round: {total:7.1} ms | min {:.1} / median {:.1} / max {:.1} ms | last {} KB",
            sorted[0],
            sorted[sorted.len() / 2],
            sorted[sorted.len() - 1],
            bytes / 1024
        );
        println!("reveal: {reveal_ms:7.1} ms  {:5} KB", reveal_bytes / 1024);
    }
}

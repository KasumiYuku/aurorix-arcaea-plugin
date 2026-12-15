use aurorix_render::{CanvasKit, Color, Gradient, RenderRequest, TextStyle};
use aurorix_render::skia_safe::{Image, Paint, Rect};
use aurorix_render::skia_safe::paint::Style;
use crate::cards::memo;
use crate::cards::sketch;
use crate::cards::theme::{B50Theme, Theme, self};
use crate::cards::widgets::{PlayerBadge, self};
use crate::domain::{BoardKind, BoardRow, OverBand};

pub mod card;
pub mod bake;
pub mod header;
pub mod skin;
pub mod themes;

use card::{draw_cards, row_band};
use header::{best_avg_label, draw_character, draw_decals, draw_footer, draw_header, draw_wall, draw_wall_sheet, mean_rating, wall_sheet};

pub const CARD_WIDTH: i32 = 2600;

pub const CARD_HEIGHT: i32 = 3048;

pub const FILE_NAME: &str = "b50.png";

pub const MAIN_SLOTS: usize = 50;

pub const RECENT_SLOTS: usize = 10;

thread_local! {
    static SKIN: std::cell::RefCell<Option<std::rc::Rc<B50Theme>>> = const {
        std::cell::RefCell::new(None)
    };
}

struct SkinScope(Option<std::rc::Rc<B50Theme>>);

impl Drop for SkinScope {
    fn drop(&mut self) {
        SKIN.with(|cell| *cell.borrow_mut() = self.0.take());
    }
}

fn skin() -> std::rc::Rc<B50Theme> {
    SKIN.with(|cell| cell.borrow().clone())
        .unwrap_or_else(|| std::rc::Rc::new(B50Theme::official().clone()))
}

fn enter_skin(value: &B50Theme) -> SkinScope {
    let previous = SKIN.with(|cell| cell.borrow_mut().replace(std::rc::Rc::new(value.clone())));
    SkinScope(previous)
}

fn canvas_h(t: &B50Theme) -> f32 {
    t.canvas.height * RS
}

const RS: f32 = 2.0;

fn sx(value: f32) -> f32 {
    (value * RS).round()
}

fn sf(value: f32) -> f32 {
    value * RS
}

fn font_size(design: f32) -> u32 {
    (design * RS).round().max(1.0) as u32
}

fn style(family: &str, design: f32, ink: Color) -> TextStyle {
    theme::style(family, font_size(design), ink)
}

fn grid_x0() -> f32 {
    let t = skin();
    sx(t.grid.x0)
}

fn grid_dw() -> f32 {
    let t = skin();
    sx(t.grid.dw)
}

fn card_h() -> f32 {
    let t = skin();
    sx(t.grid.ch)
}

fn row_dh() -> f32 {
    let t = skin();
    sx(t.grid.row_dh)
}

fn top10_y0() -> f32 {
    let t = skin();
    sx(t.grid.top10_y0)
}

fn best10_y0() -> f32 {
    let t = skin();
    sx(t.grid.best10_y0)
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    widgets::rect(x, y, width, height)
}

fn solid(ink: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(ink.to_skia());
    paint
}

fn shader_paint(gradient: &Gradient, area: Rect, style: Style, thick: f32) -> Option<Paint> {
    let shader = gradient.shader(area).ok()?;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(style);
    if thick > 0.0 {
        paint.set_stroke_width(thick);
    }
    paint.set_shader(shader);
    Some(paint)
}

fn fill_vertical(kit: &CanvasKit<'_>, area: Rect, stops: &[(f32, Color)]) {
    let gradient = sketch::gradient_stops(stops);
    if let Some(paint) = shader_paint(&gradient, area, Style::Fill, 0.0) {
        kit.canvas().draw_rect(area, &paint);
    }
}

fn radial_paint(gradient: &Gradient, area: Rect) -> Option<Paint> {
    let shader = gradient.shader(area).ok()?;
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(shader);
    Some(paint)
}

#[derive(Clone, Debug)]
pub struct LibraryBand {
    pub label: String,
    pub played: i64,
    pub total: i64,
}

#[derive(Debug, Clone)]
pub struct B50Input {
    pub badge: PlayerBadge,
    pub theme: Theme,
    pub board: Option<BoardKind>,
    pub best: Vec<BoardRow>,
    pub recent: Vec<BoardRow>,
    pub ptt: Option<f64>,
    pub note: String,
    pub generated_at: Option<String>,
    pub rank_frame: Option<i32>,
    pub board_stat: Option<(String, String)>,
    pub library: Option<Vec<LibraryBand>>,
    pub anchor_upper: f64,
    pub over_count: Option<usize>,
    pub cn: bool,
    pub friend_code: String,
    pub best10_avg: Option<f64>,
    pub best50_avg: Option<f64>,
    pub best_count: Option<usize>,
    pub max_ptt: Option<f64>,
    pub bot_rank: Option<i32>,
    pub bot_total: Option<i32>,
}

impl B50Input {
    pub fn new(badge: PlayerBadge, theme: Theme) -> Self {
        Self {
            badge,
            theme,
            board: None,
            best: Vec::new(),
            recent: Vec::new(),
            ptt: None,
            note: String::new(),
            generated_at: None,
            rank_frame: None,
            board_stat: None,
            library: None,
            anchor_upper: 0.0,
            over_count: None,
            cn: false,
            friend_code: String::new(),
            best10_avg: None,
            best50_avg: None,
            best_count: None,
            max_ptt: None,
            bot_rank: None,
            bot_total: None,
        }
    }

    pub fn with_board(mut self, board: BoardKind) -> Self {
        self.board = Some(board);
        self
    }

    pub fn with_best(mut self, rows: Vec<BoardRow>) -> Self {
        self.best = rows;
        self
    }

    pub fn with_recent(mut self, rows: Vec<BoardRow>) -> Self {
        self.recent = rows;
        self
    }

    pub fn with_ptt(mut self, ptt: f64) -> Self {
        if ptt > 0.0 {
            self.ptt = Some(ptt);
        }
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn with_generated_at(mut self, stamp: impl Into<String>) -> Self {
        let stamp = stamp.into();
        if !stamp.is_empty() {
            self.generated_at = Some(stamp);
        }
        self
    }

    pub fn with_rank_frame(mut self, frame: i32) -> Self {
        if frame >= 0 {
            self.rank_frame = Some(frame);
        }
        self
    }

    pub fn with_board_stat(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.board_stat = Some((label.into(), value.into()));
        self
    }

    pub fn with_library(mut self, bands: Vec<LibraryBand>) -> Self {
        let bands: Vec<LibraryBand> = bands
            .into_iter()
            .filter(|band| band.total > 0)
            .map(|band| LibraryBand {
                label: band.label,
                played: band.played.max(0).min(band.total),
                total: band.total,
            })
            .collect();
        if !bands.is_empty() {
            self.library = Some(bands);
        }
        self
    }

    pub fn library_band(&self, difficulty: crate::Difficulty) -> Option<(i64, i64)> {
        let bands = self.library.as_ref()?;
        let wanted = difficulty.as_str();
        bands
            .iter()
            .find(|band| band.label.eq_ignore_ascii_case(wanted))
            .map(|band| (band.played, band.total))
    }

    pub fn library_total(&self) -> Option<(i64, i64)> {
        let bands = self.library.as_ref()?;
        Some(
            bands
                .iter()
                .fold((0_i64, 0_i64), |(played, total), band| {
                    (played + band.played, total + band.total)
                }),
        )
    }

    pub fn with_anchor_upper(mut self, anchor_upper: f64) -> Self {
        self.anchor_upper = anchor_upper;
        self
    }

    pub fn with_over_count(mut self, over_count: usize) -> Self {
        self.over_count = Some(over_count);
        self
    }

    pub fn with_averages(
        mut self,
        avg_best10: Option<f64>,
        avg_best50: Option<f64>,
        best_count: usize,
    ) -> Self {
        self.best10_avg = avg_best10.filter(|value| *value > 0.0);
        self.best50_avg = avg_best50.filter(|value| *value > 0.0);
        if best_count > 0 {
            self.best_count = Some(best_count);
        }
        self
    }

    pub fn with_max_ptt(mut self, max_ptt: f64) -> Self {
        if max_ptt > 0.0 {
            self.max_ptt = Some(max_ptt);
        }
        self
    }

    pub fn with_bot_rank(mut self, rank: i64, total: i64) -> Self {
        if rank > 0 {
            self.bot_rank = Some(rank.min(i64::from(i32::MAX)) as i32);
        }
        if total > 0 {
            self.bot_total = Some(total.min(i64::from(i32::MAX)) as i32);
        }
        self
    }

    pub fn with_friend_code(mut self, code: impl Into<String>) -> Self {
        self.friend_code = code.into().trim().to_string();
        self
    }

    pub fn with_cn(mut self, cn: bool) -> Self {
        self.cn = cn;
        self
    }

    pub fn empty_slots(&self) -> usize {
        MAIN_SLOTS.saturating_sub(self.board_rows().len())
    }

    pub fn board_rows(&self) -> Vec<&BoardRow> {
        self.best
            .iter()
            .chain(self.recent.iter())
            .take(MAIN_SLOTS)
            .collect()
    }
}

pub fn request(input: &B50Input) -> RenderRequest {
    let (width, height) =
        themes::size(&input.theme).unwrap_or_else(|| card_size(input.theme.b50()));
    crate::cards::harness::card_request(width, height)
}

pub fn card_size(skin: &B50Theme) -> (i32, i32) {
    (
        (skin.canvas.width * RS).round().max(1.0) as i32,
        (skin.canvas.height * RS).round().max(1.0) as i32,
    )
}

pub fn card(input: B50Input) -> aurorix_plugin::RenderCard {
    let request = request(&input);
    let cache_key = memo::fingerprint_page("b50-hd4", theme::ThemePage::B50, &input.theme, &input);
    aurorix_plugin::RenderCard::new(request, FILE_NAME, move |kit| paint(kit, &input))
        .with_cache_key(cache_key)
}

fn board_kicker(board: Option<BoardKind>) -> String {
    let t = skin();
    t.kicker(board.map(BoardKind::as_str)).to_string()
}

fn accent_rgb(board: Option<BoardKind>) -> Color {
    let t = skin();
    match board {
        Some(BoardKind::Pm50) => t.colors.accent.violet.0,
        Some(BoardKind::Fr50) => t.colors.accent.rose.0,
        Some(BoardKind::X50) => t.colors.accent.red.0,
        Some(BoardKind::Nm50) => t.colors.accent.grey.0,
        Some(BoardKind::Mx50) => t.colors.accent.gold.0,
        Some(BoardKind::ZeroLoss) => t.colors.accent.jade.0,
        Some(BoardKind::Ol50) => t.colors.accent.orange.0,
        _ => t.colors.accent.teal.0,
    }
}

fn mix_with_paper(ink: Color, paper: Color, ratio: f64) -> Color {
    let blend = |value: u8, base: u8| -> u8 {
        let mixed = ratio * f64::from(value) + (1.0 - ratio) * f64::from(base);
        mixed.round().clamp(0.0, 255.0) as u8
    };
    Color::new(
        blend(ink.r, paper.r),
        blend(ink.g, paper.g),
        blend(ink.b, paper.b),
        ink.a,
    )
}

pub(crate) fn clear_tick_ink(clear_type: Option<i32>, score: i64) -> Color {
    let t = skin();
    match clear_type {
        Some(3) | Some(6) => t.colors.tick.pm.0,
        Some(2) => t.colors.tick.fr.0,
        Some(5) => t.colors.tick.hc.0,
        Some(4) => t.colors.tick.ec.0,
        Some(1) => t.colors.tick.nc.0,
        Some(0) => t.colors.tick.tl.0,
        _ => score_tier_tick(score),
    }
}

fn clear_tick(row: &BoardRow) -> Color {
    clear_tick_ink(row.clear_type, row.score)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScoreTier {
    Pm,
    Nc,
    Unknown,
}

pub(crate) fn score_tier(score: i64) -> ScoreTier {
    if score >= 10_000_000 {
        ScoreTier::Pm
    } else if score >= 9_900_000 {
        ScoreTier::Nc
    } else {
        ScoreTier::Unknown
    }
}

fn score_tier_tick(score: i64) -> Color {
    let t = skin();
    match score_tier(score) {
        ScoreTier::Pm => t.colors.tick.pm.0,
        ScoreTier::Nc => t.colors.tick.nc.0,
        ScoreTier::Unknown => t.colors.tick.unknown.0,
    }
}

fn score_ink(row: &BoardRow) -> Color {
    let t = skin();
    match row.clear_type {
        Some(3) | Some(6) => t.colors.score_ink.pm.0,
        Some(2) => t.colors.score_ink.fr.0,
        Some(5) => t.colors.score_ink.hc.0,
        Some(4) => t.colors.score_ink.ec.0,
        Some(1) => t.colors.score_ink.nc.0,
        Some(0) => t.colors.score_ink.tl.0,
        _ => score_tier_ink(row.score),
    }
}

fn score_tier_ink(score: i64) -> Color {
    let t = skin();
    match score_tier(score) {
        ScoreTier::Pm => t.colors.score_ink.pm.0,
        ScoreTier::Nc => t.colors.score_ink.nc.0,
        ScoreTier::Unknown => t.colors.score_ink.unknown.0,
    }
}

fn tick_ink(board: Option<BoardKind>, row: &BoardRow) -> Color {
    let t = skin();
    if board != Some(BoardKind::Ol50) {
        return clear_tick(row);
    }
    match row_band(row) {
        Some(OverBand::Held) => t.colors.band.cleared.0,
        Some(OverBand::Underperform) | Some(OverBand::Normal) => t.colors.band.low.0,
        Some(OverBand::Mild) => t.colors.band.mid.0,
        Some(OverBand::Heavy) => t.colors.band.high.0,
        Some(OverBand::Disaster) => t.colors.band.disaster.0,
        None => {
            if row.span >= 0.8 {
                t.colors.band.high.0
            } else if row.span >= 0.3 {
                t.colors.band.mid.0
            } else {
                t.colors.band.low.0
            }
        }
    }
}

pub const STAT_DECIMALS: usize = 5;

pub(super) fn header_stats(input: &B50Input, rows: &[&BoardRow], decimals: usize) -> Vec<(String, String)> {
    let t = skin();
    let top10: Vec<&BoardRow> = rows.iter().take(10).copied().collect();
    let best10 = input.best10_avg.unwrap_or_else(|| mean_rating(&top10));
    let best50 = input.best50_avg.unwrap_or_else(|| mean_rating(rows));
    let count = input.best_count.unwrap_or(0);
    if input.board == Some(BoardKind::Ol50) {
        if let Some((label, value)) = input.board_stat.clone() {
            let mut out = vec![(label, value)];
            if input.anchor_upper > 0.0 {
                out.push((
                    t.texts.stat_anchor.clone(),
                    format!("{input_anchor:.decimals$}", input_anchor = input.anchor_upper),
                ));
            }
            if let Some(over) = input.over_count {
                out.push((t.texts.stat_over.clone(), format!("{over} 张")));
            }
            return out;
        }
    }
    let mut out = vec![
        (
            best_avg_label(t.texts.stat_best10.as_str(), 10, count),
            format!("{best10:.decimals$}"),
        ),
        (
            best_avg_label(t.texts.stat_best50.as_str(), 50, count),
            format!("{best50:.decimals$}"),
        ),
    ];
    let third = match (input.board_stat.clone(), input.board) {
        (Some((label, value)), _) => (label, value),
        (None, None) => (
            t.texts.stat_max_ptt.clone(),
            format!("{:.decimals$}", input.max_ptt.unwrap_or(best50)),
        ),
        (None, _) => (t.texts.stat_count.clone(), rows.len().to_string()),
    };
    out.push(third);
    out
}

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    if let Some(painter) = themes::painter(&input.theme) {
        painter(kit, input);
        return;
    }
    let _theme_scope = theme::enter(input.theme.clone());
    let _scope = enter_skin(input.theme.b50());
    let rows = input.board_rows();
    match wall_sheet(kit, input, &rows).as_ref() {
        Some(sheet) => draw_wall_sheet(kit, sheet),
        None => draw_wall(kit, input, &rows),
    }
    draw_header(kit, input, &rows);
    draw_character(kit, input);
    draw_cards(kit, input, &rows);
    draw_footer(kit, input);
    draw_decals(kit, input);
}

type ArtPlate = (Vec<u8>, usize, usize);

#[derive(Clone)]
struct WallSheet {
    image: Image,
    width: i32,
    height: i32,
    glass: Option<Image>,
}

struct HeaderPlate {
    area: Rect,
    name: String,
    cx: f32,
    cy: f32,
    size: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(all(test, feature = "visual-tests"))]
    use crate::cards::{harness, CardKind};
    use crate::model::Grade;

    use super::card::{card_cell, grid_cw};
    use crate::model::Difficulty;

    fn sample_row(index: usize, judged: bool) -> BoardRow {
        BoardRow {
            rank: index + 1,
            song_id: String::from("abstrusedilemma"),
            title: format!("Abstruse Dilemma {index:02}"),
            difficulty: Difficulty::Future,
            constant: 9.6 + (index % 5) as f64 * 0.1,
            has_constant: true,
            score: 9_978_342 - (index as i64 % 7) * 1_000,
            rating: 12.4 - index as f64 * 0.01,
            grade: Grade::Ex,
            far: if judged { 2 + (index % 4) as i64 } else { 0 },
            normal_perfect: if judged { 3 + (index % 6) as i64 } else { 0 },
            lost: if judged {
                if index.is_multiple_of(9) {
                    1
                } else {
                    0
                }
            } else {
                0
            },
            object_amount: 1100,
            clear_type: Some(2 + (index % 2) as i32),
            has_judgement: judged,
            band: Some(OverBand::ALL[index % OverBand::ALL.len()]),
            span: 0.3 + index as f64 * 0.01,
            pressure: 0.0,
            play_at: None,
            mess: 0.12,
            over_delta: 0.08,
            has_over_level: true,
            over_level: Some(0.3),
            over_band: None,
            over_mess: None,
            backend_pressure: None,
        }
    }

    fn sample_input(best: usize, recent: usize, judged: bool) -> B50Input {
        B50Input::new(
            PlayerBadge::new("Afkeru")
                .with_ptt(12.31)
                .with_star(8)
                .with_subtitle("国际服 · 好友码 431343680")
                .with_avatar("char_icons/unknown_icon.png")
                .with_banner("banners/course_banner_01.png")
                .with_character("characters/71u_s1.png"),
            Theme::official(),
        )
        .with_best((0..best).map(|index| sample_row(index, judged)).collect())
        .with_recent((0..recent).map(|index| sample_row(index, judged)).collect())
        .with_ptt(12.31)
        .with_note("B30 与最近成绩")
        .with_generated_at("2025/11/20 12:34")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn render_with(input: &B50Input) -> Vec<u8> {
        let harness = harness::Harness::new();
        harness.render(request(input), |kit| paint(kit, input))
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn decoded(input: &B50Input) -> (Vec<u8>, harness::Pixels) {
        let bytes = render_with(input);
        let pixels = harness::decode(&bytes).expect("解码 b50");
        (bytes, pixels)
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn ink(pixels: &harness::Pixels, area: (f32, f32, f32, f32)) -> f64 {
        pixels.ink_ratio(
            area.0 as u32,
            area.1 as u32,
            area.2 as u32,
            area.3 as u32,
            2,
        )
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn dark(pixels: &harness::Pixels, area: (f32, f32, f32, f32), threshold: u32) -> usize {
        let mut count = 0;
        let mut y = area.1 as u32;
        while y < (area.1 + area.3) as u32 && y < pixels.height {
            let mut x = area.0 as u32;
            while x < (area.0 + area.2) as u32 && x < pixels.width {
                let [r, g, b, _] = pixels.at(x, y);
                if (u32::from(r) + u32::from(g) + u32::from(b)) / 3 < threshold {
                    count += 1;
                }
                x += 1;
            }
            y += 1;
        }
        count
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn region_diff(
        left: &harness::Pixels,
        right: &harness::Pixels,
        area: (f32, f32, f32, f32),
    ) -> usize {
        let mut count = 0;
        let mut y = area.1 as u32;
        while y < (area.1 + area.3) as u32 && y < left.height.min(right.height) {
            let mut x = area.0 as u32;
            while x < (area.0 + area.2) as u32 && x < left.width.min(right.width) {
                if left.at(x, y) != right.at(x, y) {
                    count += 1;
                }
                x += 1;
            }
            y += 1;
        }
        count
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn signature(pixels: &harness::Pixels) -> Vec<u32> {
        let mut out = Vec::new();
        let mut y = 0;
        while y < pixels.height {
            let mut x = 0;
            while x < pixels.width {
                out.push(u32::from_be_bytes(pixels.at(x, y)));
                x += 6;
            }
            y += 6;
        }
        out
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn differences(left: &[u32], right: &[u32]) -> usize {
        left.iter().zip(right).filter(|(a, b)| a != b).count()
    }


    #[cfg(all(test, feature = "visual-tests"))]
    fn probe_theme(json: &str) -> Theme {
        let b50: crate::cards::theme::B50Theme = serde_json::from_str(json).expect("解析 b50 蓝图");
        let mut inner = Theme::official().inner().clone();
        inner.name = String::from("probe");
        inner.pages = vec![theme::ThemePage::B50];
        inner.b50 = b50;
        inner.digest = 0xB50;
        Theme::new(inner)
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn reddish(pixels: &harness::Pixels, area: (u32, u32, u32, u32)) -> usize {
        let mut count = 0;
        let mut y = area.1;
        while y < area.1 + area.3 && y < pixels.height {
            let mut x = area.0;
            while x < area.0 + area.2 && x < pixels.width {
                let pixel = pixels.at(x, y);
                if pixel[0] > 170 && pixel[1] < 90 && pixel[2] < 90 {
                    count += 1;
                }
                x += 1;
            }
            y += 1;
        }
        count
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn magenta(pixels: &harness::Pixels, area: (u32, u32, u32, u32)) -> usize {
        let mut count = 0;
        let mut y = area.1;
        while y < area.1 + area.3 && y < pixels.height {
            let mut x = area.0;
            while x < area.0 + area.2 && x < pixels.width {
                let pixel = pixels.at(x, y);
                if pixel[0] > 170 && pixel[1] < 90 && pixel[2] > 170 {
                    count += 1;
                }
                x += 1;
            }
            y += 1;
        }
        count
    }

    #[test]
    fn a_play_inside_the_ability_line_is_never_called_da_biao() {
        let mut row = sample_row(0, true);
        row.band = Some(OverBand::Normal);
        row.span = -0.32;
        row.over_level = Some(-0.32);
        assert_eq!(row_band(&row), None, "线内 EX 不许记达标");
        row.band = None;
        assert_eq!(row_band(&row), None, "后端缺 band 时也不许本地回退成达标");
        row.score = 9_850_000;
        row.span = 0.0;
        assert_eq!(row_band(&row), None, "跨度归零的 EX 也不许记达标");
        row.span = 0.32;
        assert_eq!(row_band(&row), Some(OverBand::Normal), "越级上 EX 才是达标");
        row.score = 9_978_342;
        assert_eq!(row_band(&row), Some(OverBand::Held), "越级上 EX+ 仍是攻克");
        row.band = None;
        row.span = -0.2;
        row.score = 9_700_000;
        assert_eq!(
            row_band(&row),
            Some(OverBand::Underperform),
            "线内翻车仍要报警"
        );
    }

    #[test]
    fn case_232_board_name_follows_the_board() {
        use crate::domain::BoardKind;
        let cases = [
            (None, "BEST 50"),
            (Some(BoardKind::Pm50), "PURE MEMORY 50"),
            (Some(BoardKind::Fr50), "FULL RECALL 50"),
            (Some(BoardKind::X50), "SO CLOSE 50"),
            (Some(BoardKind::Nm50), "NEAR MAX 50"),
            (Some(BoardKind::Mx50), "MAX PM 50"),
            (Some(BoardKind::ZeroLoss), "ZERO LOSS 50"),
            (Some(BoardKind::Ol50), "OVER LEVEL 50"),
        ];
        for (board, want) in cases {
            let mut input = B50Input::new(PlayerBadge::new("tester"), Theme::official());
            if let Some(kind) = board {
                input = input.with_board(kind);
            }
            assert_eq!(
                themes::board_name(&input),
                want,
                "刊头名必须跟着榜面走: {board:?}"
            );
        }
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_230_theme_json_b50_overrides_reach_the_canvas() {
        let probe = probe_theme(
            r##"{
                "canvas": { "width": 1000.0, "height": 1200.0 },
                "colors": { "tick": { "pm": "#FF00FFFF", "fr": "#FF00FFFF" } },
                "card": { "frame": "rounded", "corners": [24, 24, 24, 24] },
                "texts": {
                    "kicker": { "default": "THEME PROBE 50" },
                    "decals": [
                        { "text": "DECAL {{name}}", "x": 40.0, "y": 1150.0, "size": 28.0, "color": "#FF0000FF" }
                    ]
                }
            }"##,
        );
        assert_eq!(probe.b50().canvas.width, 1000.0);
        assert_eq!(probe.b50().grid.cw, 228.0, "未声明的字段必须继承官版");
        let mut input = sample_input(50, 10, true);
        input.theme = probe;
        let (bytes, pixels) = decoded(&input);
        assert_eq!(
            harness::image_size(&bytes),
            Some((2000, 2400)),
            "画布尺寸必须由 theme.json 决定"
        );
        assert_eq!(pixels.width, 2000);
        assert_eq!(pixels.height, 2400);
        let decal = reddish(&pixels, (80, 2280, 900, 90));
        assert!(decal > 200, "画布装饰文字必须真的画上去: {decal}");
        let bar = magenta(&pixels, (85, 690, 14, 76));
        assert!(bar > 12, "按 clear_type 的灯条色必须生效: {bar}");
        let official = {
            let mut input = sample_input(50, 10, true);
            input.theme = Theme::official();
            decoded(&input)
        };
        assert_eq!(
            harness::image_size(&official.0),
            Some((CARD_WIDTH as u32, CARD_HEIGHT as u32)),
            "官版必须还是 2600×3048"
        );
        let official_red = reddish(&official.1, (80, 2280, 900, 90));
        assert!(
            decal > official_red + 200,
            "装饰文字必须只出现在自定义主题上: {decal} vs {official_red}"
        );
        let official_magenta = magenta(&official.1, (85, 690, 14, 76));
        assert!(
            official_magenta < bar,
            "灯条改色必须只作用于自定义主题: {bar} vs {official_magenta}"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_231_theme_kicker_and_footer_come_from_json() {
        let probe = probe_theme(
            r#"{
                "texts": {
                    "kicker": { "default": "CUSTOM 50" },
                    "footer_left": "SNAP ",
                    "decals": []
                }
            }"#,
        );
        let mut input = sample_input(6, 4, true);
        input.theme = probe;
        let (_, pixels) = decoded(&input);
        let kicker = ink(&pixels, (80.0, 60.0, 700.0, 90.0));
        assert!(kicker > 0.01, "刊头文字必须画出来: {kicker}");
        let footer = ink(&pixels, (80.0, 2900.0, 700.0, 60.0));
        assert!(footer > 0.0005, "页脚文字必须画出来: {footer}");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_208() {
        assert_eq!(CARD_WIDTH, 2600, "1300 × 2 = 2600");
        assert_eq!(CARD_HEIGHT, 3048, "1524 × 2 = 3048");
        assert!(
            CardKind::B50.spec().accepts(CARD_WIDTH, CARD_HEIGHT),
            "规格表必须登记设备像素尺寸 2600×3048"
        );
        let input = sample_input(50, 10, true);
        let (bytes, pixels) = decoded(&input);
        assert_eq!(
            harness::image_size(&bytes),
            Some((CARD_WIDTH as u32, CARD_HEIGHT as u32)),
            "出图必须是 2600×3048 设备像素"
        );
        assert!(
            pixels.ink_ratio(0, 0, CARD_WIDTH as u32, CARD_HEIGHT as u32, 4) > 0.03,
            "整张卡片必须有足够墨迹"
        );
        let tick = pixels.at(100, (top10_y0() + sx(50.0)) as u32);
        assert_eq!(
            &tick[..3],
            &[0x9A, 0x4E, 0xC2],
            "左缘竖签在卡边内侧 5, 颜色按这一行 clear_type(FR) 的柔雾灯色"
        );
    }

    #[test]
    fn case_209() {
        assert_eq!(B50Theme::official().grid.columns, 5, "横向永远五列");
        assert_eq!(B50Theme::official().grid.rows_top + B50Theme::official().grid.rows_best, 10, "前十两行 + 后四十行八行");
        let mut per_row: Vec<usize> = vec![0; 10];
        for index in 0..50 {
            let (x, y) = card_cell(index).expect("五十格都要落在版面上");
            let column = ((x - grid_x0()) / grid_dw()).round() as usize;
            let row = if y < best10_y0() {
                ((y - top10_y0()) / row_dh()).round() as usize
            } else {
                B50Theme::official().grid.rows_top + ((y - best10_y0()) / row_dh()).round() as usize
            };
            assert_eq!(column, index % 5, "第 {index} 张的列号");
            assert_eq!(row, index / 5, "第 {index} 张的行号");
            per_row[row] += 1;
        }
        assert!(per_row.iter().all(|count| *count == 5), "每行正好五张卡");
        let (last_x, last_y) = card_cell(49).expect("第五十格");
        assert!(
            last_x + grid_cw() <= CARD_WIDTH as f32,
            "最后一列 {} 不能越过画布右边",
            last_x + grid_cw()
        );
        assert!(
            last_y + card_h() <= CARD_HEIGHT as f32,
            "最后一行 {} 要给页脚留出位置",
            last_y + card_h()
        );
    }

    #[test]
    fn case_210() {
        assert_eq!(card_h(), 196.0, "卡高 98 × 2 = 196");
        assert_eq!(grid_cw(), 456.0, "卡宽 228 × 2 = 456");
        assert_eq!(row_dh(), 232.0, "行距 116 × 2 = 232");
        assert_eq!(grid_dw(), 492.0, "列距 246 × 2 = 492");
        assert_eq!(grid_x0(), 88.0, "左轴 44 × 2 = 88");
        assert_eq!(top10_y0(), 624.0, "前十顶 312 × 2 = 624");
        assert_eq!(best10_y0(), 1088.0, "后四十顶 544 × 2 = 1088");
        assert_eq!(grid_dw() - grid_cw(), 36.0, "横向缝 18 × 2 = 36");
        assert_eq!(row_dh() - card_h(), 36.0, "纵向缝 18 × 2 = 36");
    }

    #[test]
    fn case_211() {
        let top_bottom = top10_y0() + row_dh() + card_h();
        let section = best10_y0() - top_bottom;
        assert_eq!(
            section, 36.0,
            "网格上下同距: 段距 36 与常规缝 36 一致, 没有额外留白"
        );
        assert_eq!(
            best10_y0() - top10_y0(),
            464.0,
            "两块之间正好是两个行距(2 × 232 = 464)"
        );
        let union_top = top10_y0();
        let union_bottom = best10_y0() + 7.0 * row_dh() + card_h();
        assert!(
            union_bottom < CARD_HEIGHT as f32,
            "最后一排卡底 {union_bottom} 必须收在画布内"
        );
        assert!(union_top > 0.0, "第一排卡顶必须落在画布内");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_212() {
        let harness = harness::Harness::new();
        let mut seen: Vec<(&'static str, Vec<u32>)> = Vec::new();
        let mut over_pixels = None;
        for kind in BoardKind::ALL {
            let mut input = sample_input(50, 10, true);
            input.board = Some(kind);
            let bytes = harness.render(request(&input), |kit| paint(kit, &input));
            let pixels = harness::decode(&bytes).expect("解码榜面");
            assert_eq!(
                harness::image_size(&bytes),
                Some((CARD_WIDTH as u32, CARD_HEIGHT as u32)),
                "{kind} 也必须出 2600×3048"
            );
            assert!(!pixels.blank(), "{kind} 不能是空白图");
            assert!(
                ink(&pixels, (116.0, 200.0, 1960.0, 112.0)) > 0.02,
                "{kind} 刊头必须画上去"
            );
            seen.push((kind.as_str(), signature(&pixels)));
            if kind == BoardKind::Ol50 {
                over_pixels = Some(pixels);
            }
        }
        assert_eq!(seen.len(), BoardKind::ALL.len(), "六个榜面都要渲染一次");
        for left in 0..seen.len() {
            for right in (left + 1)..seen.len() {
                let changed = differences(&seen[left].1, &seen[right].1);
                assert!(
                    changed > 40,
                    "{} 与 {} 的输出几乎一样, 只有 {changed} 个采样点不同",
                    seen[left].0,
                    seen[right].0
                );
            }
        }
        let over = over_pixels.expect("越级榜必须渲染过");
        assert!(
            dark(&over, (150.0, 900.0, 120.0, 240.0), 200) > 60,
            "越级榜第一格的档位词与名次必须画上去"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_213() {
        let judged = sample_input(50, 10, true);
        let plain = sample_input(50, 10, false);
        let (_, judged_pixels) = decoded(&judged);
        let (_, plain_pixels) = decoded(&plain);
        assert!(
            dark(&judged_pixels, (176.0, 1080.0, 200.0, 80.0), 170) > 60,
            "卡底 P/F/L 三列必须真的画出来, 深色像素只有 {}",
            dark(&judged_pixels, (176.0, 1080.0, 200.0, 80.0), 170)
        );
        let changed = differences(&signature(&judged_pixels), &signature(&plain_pixels));
        assert!(
            changed > 20,
            "有判定和无判定的画面必须不同, 实际只差 {changed} 个采样点"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_214() {
        let mut low = sample_input(50, 10, true);
        let mut high = low.clone();
        low.badge.ptt = Some(9.87);
        high.badge.ptt = Some(12.31);
        let (_, low_pixels) = decoded(&low);
        let (_, high_pixels) = decoded(&high);
        let badge_area = (240.0, 420.0, 180.0, 180.0);
        assert!(
            region_diff(&low_pixels, &high_pixels, badge_area) > 30,
            "段位徽章里的 PTT 必须真的画上去"
        );
        assert!(
            ink(&low_pixels, (120.0, 300.0, 220.0, 300.0)) > 0.05,
            "页头头像菱形必须画上去"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_215() {
        let empty = B50Input::new(PlayerBadge::new("Afkeru"), Theme::official());
        let (bytes, pixels) = decoded(&empty);
        assert_eq!(
            harness::image_size(&bytes),
            Some((CARD_WIDTH as u32, CARD_HEIGHT as u32)),
            "空榜也必须出 2600×3048"
        );
        assert!(!pixels.blank(), "空榜不能是空白图");
        assert!(
            ink(&pixels, (0.0, 0.0, CARD_WIDTH as f32, CARD_HEIGHT as f32)) > 0.01,
            "空榜也要有纸面与页头"
        );
        let mut bare = sample_input(50, 10, true);
        bare.badge.avatar = None;
        bare.badge.character = None;
        bare.badge.banner = None;
        for row in bare.best.iter_mut() {
            row.song_id = String::from("no-such-jacket");
        }
        let (bytes, pixels) = decoded(&bare);
        assert!(
            harness::image_size(&bytes) == Some((CARD_WIDTH as u32, CARD_HEIGHT as u32)),
            "没有曲绘与立绘时仍然是同一张画布"
        );
        assert!(!pixels.blank(), "没有素材时不能画出空白图");
        assert!(
            ink(&pixels, (0.0, 430.0, CARD_WIDTH as f32, 300.0)) > 0.03,
            "没有曲绘时卡片仍要画出来"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_216() {
        let mut input = sample_input(50, 10, true);
        input.generated_at = Some(String::from("2025/11/20 12:34"));
        let (_, with_stamp) = decoded(&input);
        input.generated_at = None;
        let (_, without) = decoded(&input);
        let footer = (88.0, 2940.0, 700.0, 60.0);
        assert!(
            dark(&with_stamp, footer, 200) > 40,
            "有生成时间时左端要写 Created At"
        );
        assert!(
            region_diff(&with_stamp, &without, footer) > 40,
            "没有生成时间时这一整段不该有任何字形"
        );
        assert!(
            dark(&without, footer, 200) < dark(&with_stamp, footer, 200),
            "去掉生成时间之后页脚左端的墨迹必须变少"
        );
    }

    #[test]
    fn case_217() {
        let wrapped = card(sample_input(50, 10, true));
        assert_eq!(wrapped.request.width, CARD_WIDTH);
        assert_eq!(wrapped.request.height, CARD_HEIGHT);
        assert_eq!(wrapped.label, FILE_NAME);
    }

    #[test]
    fn case_218_avg_labels_follow_denominator() {
        let window = sample_input(10, 0, true).with_averages(Some(12.4), Some(2.48), 0);
        let rows = window.board_rows();
        let stats = header_stats(&window, &rows, STAT_DECIMALS);
        assert_eq!(stats[0].0, "BEST 10 AVG", "窗口口径: 标签照满榜数写");
        assert_eq!(stats[1].0, "BEST 50 AVG");
        assert_eq!(stats[1].1, "2.48000", "后端按窗口除, 插件只透传不再除一次");

        let counted = window.with_averages(Some(12.4), Some(12.4), 10);
        let rows = counted.board_rows();
        let stats = header_stats(&counted, &rows, STAT_DECIMALS);
        assert_eq!(stats[0].0, "BEST 10 AVG");
        assert_eq!(stats[1].0, "BEST 10 AVG", "条数口径: 分母就是后端的 count");
    }

    #[test]
    fn case_220_clear_state_colors_pair_tick_with_score_ink() {
        let mut row = sample_row(0, true);
        let states: [(i32, Color, Color); 6] = [
            (3, B50Theme::official().colors.tick.pm.0, B50Theme::official().colors.score_ink.pm.0),
            (2, B50Theme::official().colors.tick.fr.0, B50Theme::official().colors.score_ink.fr.0),
            (5, B50Theme::official().colors.tick.hc.0, B50Theme::official().colors.score_ink.hc.0),
            (1, B50Theme::official().colors.tick.nc.0, B50Theme::official().colors.score_ink.nc.0),
            (4, B50Theme::official().colors.tick.ec.0, B50Theme::official().colors.score_ink.ec.0),
            (0, B50Theme::official().colors.tick.tl.0, B50Theme::official().colors.score_ink.tl.0),
        ];
        for (clear, tick, ink) in states {
            row.clear_type = Some(clear);
            assert_eq!(tick_ink(None, &row), tick, "clear_type {clear} 的竖签");
            assert_eq!(score_ink(&row), ink, "clear_type {clear} 的分数墨色");
        }
        row.clear_type = Some(6);
        assert_eq!(tick_ink(None, &row), B50Theme::official().colors.tick.pm.0);
        assert_eq!(score_ink(&row), B50Theme::official().colors.score_ink.pm.0);
        row.clear_type = None;
        row.score = 10_000_000;
        assert_eq!(tick_ink(None, &row), B50Theme::official().colors.tick.pm.0);
        assert_eq!(score_ink(&row), B50Theme::official().colors.score_ink.pm.0);
        row.score = 9_900_000;
        assert_eq!(tick_ink(None, &row), B50Theme::official().colors.tick.nc.0);
        assert_eq!(score_ink(&row), B50Theme::official().colors.score_ink.nc.0);
        row.score = 9_899_999;
        assert_eq!(tick_ink(None, &row), B50Theme::official().colors.tick.unknown.0);
        assert_eq!(score_ink(&row), B50Theme::official().colors.score_ink.unknown.0);
        row.clear_type = Some(3);
        row.score = 9_000_000;
        let ol_pm = tick_ink(Some(BoardKind::Ol50), &row);
        row.clear_type = Some(0);
        let ol_tl = tick_ink(Some(BoardKind::Ol50), &row);
        assert_eq!(ol_pm, ol_tl, "越级榜的竖签仍按 OverBand, 不看通关状态");
        assert_ne!(ol_pm, B50Theme::official().colors.tick.pm.0, "越级榜不吃通关状态的配色");
        row.clear_type = Some(3);
        assert_eq!(score_ink(&row), B50Theme::official().colors.score_ink.pm.0);
    }

    #[test]
    fn case_219_x50_stats_use_real_counts() {
        let short = sample_input(3, 0, true)
            .with_board(BoardKind::X50)
            .with_averages(Some(9.740133), Some(9.740133), 3)
            .with_board_stat("F + L ≤ 2", "3");
        let rows = short.board_rows();
        let stats = header_stats(&short, &rows, STAT_DECIMALS);
        assert_eq!(stats[1].0, "BEST 3 AVG", "不满 50 张时标签写实际条数");
        assert_eq!(stats[1].1, "9.74013", "值除以实际条数");
        assert_eq!(stats[2].0, "F + L ≤ 2");
        assert_eq!(stats[2].1, "3");
    }

    #[test]
    fn case_233_wall_follows_the_score_fingerprint() {
        let official = sample_input(3, 0, false);
        let rows = official.board_rows();
        let first = header::wall_jacket(&official, &rows, None).expect("默认主题必须选出曲绘");
        let again = header::wall_jacket(&official, &rows, None).expect("默认主题必须选出曲绘");
        assert_eq!(first, again, "同一份成绩指纹两次必须命中同一张曲绘");
        assert!(
            crate::cards::pages::b50::card(official).cache_key.is_some(),
            "指纹固定背景后默认主题必须吃成品图缓存"
        );
        let dark = B50Input::new(PlayerBadge::new("Afkeru"), Theme::by_name("official_dark"));
        assert!(
            crate::cards::pages::b50::card(dark).cache_key.is_some(),
            "暗侧官方主题同样按指纹固定背景并吃成品图缓存"
        );
        let pool: Vec<&str> = (0..crate::cards::jacket_pool::pool_len())
            .filter_map(crate::cards::jacket_pool::pool_at)
            .collect();
        assert!(
            !pool.is_empty(),
            "曲绘池必须可读(检查 assets/jacket_pool.json)"
        );
        let mut picks: Vec<String> = Vec::new();
        for index in 0..16usize {
            let mut input = sample_input(3 + index, 0, false);
            input.theme = match index % 2 {
                0 => Theme::by_name("official_dark"),
                _ => Theme::official(),
            };
            let rows = input.board_rows();
            let picked = header::wall_jacket(&input, &rows, input.theme.b50().wall.art.as_deref())
                .expect("必须选出曲绘");
            assert!(
                input.theme.b50().wall.art.is_none(),
                "{} 不得钉死固定曲绘，背景必须走成绩指纹",
                input.theme.name
            );
            assert!(
                pool.contains(&picked.as_str()),
                "选出的曲绘必须来自 jacketpool: {picked}"
            );
            picks.push(picked);
        }
        assert!(
            picks.iter().any(|pick| pick != "tempestissimo"),
            "官方暗侧与默认主题不得全被固定成 Tempestissimo: {picks:?}"
        );
    }
}

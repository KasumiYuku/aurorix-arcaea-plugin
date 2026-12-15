use aurorix_render::{CanvasKit, Color, RenderRequest, TextStyle};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};
use crate::cards::theme::{Theme, self};
use crate::cards::widgets::PlayerBadge;
use crate::model::{Difficulty, Grade, Region};

pub mod banner;
pub mod character;
pub mod me;
pub mod theme_card;

pub use me::{ME_HEIGHT, ME_WIDTH, card, paint, request, size_of};
pub use character::{CHAR_WIDTH, char_card, char_request, char_size, paint_char};
pub use banner::{BANNER_WIDTH, banner_card, banner_request, banner_size, paint_banner};
pub use theme_card::{THEME_WIDTH, paint_theme, theme_card, theme_request, theme_size};
use me::curve_knee;

pub const MIN_HEIGHT: i32 = 360;

pub const MAX_HEIGHT: i32 = 12000;

const ME_K: f32 = 2.0;

const WALL_K: f32 = 1.4;

const PICK_BASE_W: f32 = 1440.0;

const PICK_MARGIN_X: f32 = 48.0;

const PICK_GAP: f32 = 14.0;

const PICK_GRID_TOP: f32 = 236.0;

const PICK_FOOTER_H: f32 = 120.0;

const PICK_GROUND: Color = Color::rgb(0xF3, 0xEC, 0xE1);

const PICK_PLATE: Color = Color::rgb(0xFF, 0xFD, 0xF9);

const PICK_CHIP: Color = Color::rgb(0xF3, 0xEC, 0xE1);

const PICK_RULE: Color = Color::rgb(0xE6, 0xDC, 0xCF);

const PICK_TEXT_MAIN: Color = Color::rgb(0x2B, 0x21, 0x18);

const PICK_TEXT_DIM: Color = Color::rgb(0x6E, 0x5A, 0x4F);

fn px(v: f32) -> f32 {
    (v * ME_K).round()
}

fn pt(v: f32) -> f32 {
    (v * WALL_K).round()
}

fn pti(v: f32) -> i32 {
    (v * WALL_K).round() as i32
}

fn font_wall(size: f32) -> u32 {
    size.round().max(1.0) as u32
}

fn font_wall_sf(size: f32) -> u32 {
    (size * WALL_K).round().max(1.0) as u32
}

fn wall_text(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_NARROW, font_wall_sf(size * WALL_K)).with_color(color)
}

fn wall_number(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_TITLE, font_wall(size)).with_color(color)
}

fn request_for(width: i32, height: i32) -> RenderRequest {
    crate::cards::harness::card_request(width, height)
}

#[derive(Clone, Copy)]
struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Area {
    const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    fn x1(self) -> f32 {
        self.x + self.w
    }

    fn y1(self) -> f32 {
        self.y + self.h
    }

    fn rect_d(self) -> Rect {
        Rect::from_xywh(
            px(self.x),
            px(self.y),
            px(self.x1()) - px(self.x),
            px(self.y1()) - px(self.y),
        )
    }
}

#[derive(Clone, Copy)]
struct Dash {
    len: f32,
    gap: f32,
}

#[derive(Clone, Copy)]
struct DashStyle {
    dash: Dash,
    thick: f32,
    radius: f32,
    color: Color,
}

#[derive(Debug, Clone)]
pub struct MeScore {
    pub title: String,
    pub difficulty: Difficulty,
    pub constant: f64,
    pub score: i64,
    pub ptt: f64,
    pub grade: Option<Grade>,
    pub jacket: Option<String>,
}

impl MeScore {
    pub fn new(title: impl Into<String>, difficulty: Difficulty, score: i64) -> Self {
        Self {
            title: title.into(),
            difficulty,
            constant: 0.0,
            score,
            ptt: 0.0,
            grade: None,
            jacket: None,
        }
    }

    pub fn with_constant(mut self, constant: f64) -> Self {
        self.constant = constant;
        self
    }

    pub fn with_ptt(mut self, ptt: f64) -> Self {
        self.ptt = ptt;
        self
    }

    pub fn with_grade(mut self, grade: Grade) -> Self {
        self.grade = Some(grade);
        self
    }

    pub fn with_jacket(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() {
            self.jacket = Some(key);
        }
        self
    }

    pub fn grade_or_computed(&self) -> Grade {
        self.grade
            .unwrap_or_else(|| Grade::from_score(self.score))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MeCurvePoint {
    pub at: i64,
    pub ptt: f64,
}

#[derive(Debug, Clone, Default)]
pub struct MeCurve {
    pub points: Vec<MeCurvePoint>,
    pub peak: f64,
    pub peak_at: Option<i64>,
    pub recent7: Option<f64>,
    pub recent30: Option<f64>,
    pub records30: Option<i32>,
    pub first: Option<i64>,
    pub last: Option<i64>,
}

impl MeCurve {
    pub fn empty(&self) -> bool {
        self.points.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct MeBand {
    pub kind: Difficulty,
    pub name: String,
    pub played: i32,
    pub total: i32,
    pub cleared: i32,
    pub full_combo: i32,
    pub pm: i32,
    pub ex_plus: i32,
    pub ex: i32,
    pub loss_played: f64,
    pub loss_total: f64,
}

impl MeBand {
    pub fn new(kind: Difficulty) -> Self {
        Self {
            kind,
            name: kind.as_str().to_string(),
            played: 0,
            total: 0,
            cleared: 0,
            full_combo: 0,
            pm: 0,
            ex_plus: 0,
            ex: 0,
            loss_played: 0.0,
            loss_total: 0.0,
        }
    }

    pub fn counts_loss(&self) -> bool {
        !matches!(self.kind, Difficulty::Past | Difficulty::Present)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MeBin {
    pub constant: f64,
    pub low: f64,
    pub high: f64,
    pub avg: f64,
    pub count: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MeScatter {
    pub bins: Vec<MeBin>,
    pub max_ptt: f64,
    pub avg_ptt: Option<f64>,
    pub ability: Option<f64>,
}

impl MeScatter {
    pub fn empty(&self) -> bool {
        self.bins.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MeBoardRow {
    pub rank: i32,
    pub name: String,
    pub avatar: Option<String>,
    pub ptt: Option<f64>,
    pub loss: Option<f64>,
    pub rating_frame: Option<i32>,
    pub rating_accent: Option<i32>,
    pub global_rank: Option<i32>,
    pub me: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BoardMetric {
    #[default]
    Loss,
    Ptt,
}

impl BoardMetric {
    pub fn of(region: Region) -> Self {
        match region {
            Region::Cn => Self::Ptt,
            Region::Intl => Self::Loss,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MeBoard {
    pub total: i32,
    pub rows: Vec<MeBoardRow>,
    pub gap: Option<f64>,
    pub metric: BoardMetric,
}

impl MeBoard {
    pub fn empty(&self) -> bool {
        self.total == 0 || self.rows.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MeChange {
    pub title: String,
    pub diff: String,
    pub old_score: Option<i64>,
    pub new_score: i64,
    pub at: Option<i64>,
    pub jacket: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MeInput {
    pub title: String,
    pub subtitle: String,
    pub theme: Theme,
    pub badge: PlayerBadge,
    pub user_id: String,
    pub region: Region,
    pub joined: String,
    pub updated: String,
    pub best_average: f64,
    pub best: Vec<MeScore>,
    pub recent: Vec<MeScore>,
    pub note: String,
    pub curve: Option<MeCurve>,
    pub bands: Option<Vec<MeBand>>,
    pub pm_small_p: i64,
    pub scatter: Option<MeScatter>,
    pub board: Option<MeBoard>,
    pub changes: Option<Vec<MeChange>>,
    pub rating_frame: Option<i32>,
    pub rating_accent: Option<i32>,
}

impl MeInput {
    pub fn new(badge: PlayerBadge) -> Self {
        Self {
            title: CardKind::Me.label().to_string(),
            subtitle: String::new(),
            theme: Theme::official(),
            badge,
            user_id: String::new(),
            region: Region::Intl,
            joined: String::new(),
            updated: String::new(),
            best_average: 0.0,
            best: Vec::new(),
            recent: Vec::new(),
            note: String::new(),
            curve: None,
            bands: None,
            pm_small_p: 0,
            scatter: None,
            board: None,
            changes: None,
            rating_frame: None,
            rating_accent: None,
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_user(mut self, user_id: impl Into<String>, region: Region) -> Self {
        self.user_id = user_id.into();
        self.region = region;
        self
    }

    pub fn with_joined(mut self, joined: impl Into<String>) -> Self {
        self.joined = joined.into();
        self
    }

    pub fn with_updated(mut self, updated: impl Into<String>) -> Self {
        self.updated = updated.into();
        self
    }

    pub fn with_best_average(mut self, value: f64) -> Self {
        self.best_average = value;
        self
    }

    pub fn with_best(mut self, best: Vec<MeScore>) -> Self {
        self.best = best;
        self
    }

    pub fn with_recent(mut self, recent: Vec<MeScore>) -> Self {
        self.recent = recent;
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn with_curve(mut self, curve: MeCurve) -> Self {
        self.curve = Some(curve);
        self
    }

    pub fn with_bands(mut self, bands: Vec<MeBand>) -> Self {
        self.bands = Some(bands);
        self
    }

    pub fn with_pm_small_p(mut self, small_p: i64) -> Self {
        self.pm_small_p = small_p.max(0);
        self
    }

    pub fn with_scatter(mut self, scatter: MeScatter) -> Self {
        self.scatter = Some(scatter);
        self
    }

    pub fn with_board(mut self, board: MeBoard) -> Self {
        self.board = Some(board);
        self
    }

    pub fn with_changes(mut self, changes: Vec<MeChange>) -> Self {
        self.changes = Some(changes);
        self
    }

    pub fn with_rating(mut self, frame: i32, accent: i32) -> Self {
        self.rating_frame = Some(frame);
        self.rating_accent = Some(accent);
        self
    }

    pub fn star(&self) -> u8 {
        self.badge.star.unwrap_or(0)
    }

    pub fn best_peak(&self) -> f64 {
        self.best
            .iter()
            .map(|score| score.ptt)
            .fold(0.0_f64, f64::max)
    }

    fn curve_ref(&self) -> Option<&MeCurve> {
        self.curve.as_ref().filter(|curve| !curve.empty())
    }

    fn bands_ref(&self) -> Vec<&MeBand> {
        self.bands
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .filter(|band| band.counts_loss())
            .collect()
    }

    fn changes_ref(&self) -> &[MeChange] {
        self.changes.as_deref().unwrap_or(&[])
    }

    fn board_ref(&self) -> Option<&MeBoard> {
        self.board.as_ref().filter(|board| !board.empty())
    }

    fn scatter_ref(&self) -> Option<&MeScatter> {
        self.scatter.as_ref().filter(|scatter| !scatter.empty())
    }
}

impl Default for MeInput {
    fn default() -> Self {
        Self::new(PlayerBadge::new("Afkeru").with_ptt(12.34).with_star(6)).with_subtitle("玩家档案")
    }
}

pub struct CurveScale {
    lo: f64,
    hi: f64,
    knee: bool,
    knee_ptt: f64,
    knee_frac: f64,
}

impl CurveScale {
    fn build(values: &[f64]) -> Self {
        let mut scale = Self {
            lo: 0.0,
            hi: 0.0,
            knee: false,
            knee_ptt: 0.0,
            knee_frac: 0.72,
        };
        if values.is_empty() {
            return scale;
        }
        let mut lo = values[0];
        let mut hi = values[0];
        for value in &values[1..] {
            lo = lo.min(*value);
            hi = hi.max(*value);
        }
        if hi - lo > 0.0 {
            let effective = (hi - lo).max(0.015);
            scale.lo = lo - 0.12 * effective;
            scale.hi = hi + 0.16 * effective;
            if let Some(knee) = curve_knee(values) {
                scale.knee = true;
                scale.knee_ptt = knee;
                scale.hi = hi + 0.16 * (hi - knee).max(0.015);
                scale.lo = lo - 0.12 * (knee - lo).max(0.015);
            }
        } else {
            scale.lo = lo - 0.05;
            scale.hi = lo + 0.05;
        }
        scale
    }

    fn y(&self, value: f64, top: f32, bottom: f32) -> f32 {
        if self.hi <= self.lo {
            return bottom;
        }
        let v = value.clamp(self.lo, self.hi);
        if !self.knee {
            return bottom - (bottom - top) * ((v - self.lo) / (self.hi - self.lo)) as f32;
        }
        let yk = top + self.knee_frac as f32 * (bottom - top);
        if v >= self.knee_ptt {
            if self.hi <= self.knee_ptt {
                return yk;
            }
            return yk - (yk - top) * ((v - self.knee_ptt) / (self.hi - self.knee_ptt)) as f32;
        }
        if self.knee_ptt <= self.lo {
            return yk;
        }
        bottom - (bottom - yk) * ((v - self.lo) / (self.knee_ptt - self.lo)) as f32
    }

    fn value_at(&self, y: f32, top: f32, bottom: f32) -> f64 {
        if self.hi <= self.lo || bottom <= top {
            return self.lo;
        }
        if !self.knee {
            return self.lo + f64::from((bottom - y) / (bottom - top)) * (self.hi - self.lo);
        }
        let yk = top + self.knee_frac as f32 * (bottom - top);
        if y <= yk {
            if yk <= top || self.hi <= self.knee_ptt {
                return self.hi;
            }
            return self.knee_ptt + f64::from((yk - y) / (yk - top)) * (self.hi - self.knee_ptt);
        }
        if bottom <= yk || self.knee_ptt <= self.lo {
            return self.lo;
        }
        self.lo + f64::from((bottom - y) / (bottom - yk)) * (self.knee_ptt - self.lo)
    }
}

struct ScatterPoint {
    constant: f64,
    low: f64,
    best: f64,
    avg: f64,
    count: i32,
}

impl ScatterPoint {
    fn has_data(&self) -> bool {
        self.count > 0 && self.best > 0.0
    }
}

struct AvatarSpec<'a> {
    avatar: Option<&'a str>,
    ptt: Option<f64>,
    frame: Option<i32>,
    accent: Option<i32>,
    global_rank: Option<i32>,
    with_digits: bool,
}

#[derive(Debug, Clone, Copy)]
struct PickWall {
    cols: i32,
    aspect: f32,
    inner: f32,
}

impl PickWall {
    fn cols_for(self, count: usize) -> i32 {
        if count == 0 {
            return 1;
        }
        if (count as i32) < self.cols {
            return count as i32;
        }
        self.cols
    }

    fn rows(self, count: usize) -> i32 {
        if count == 0 {
            return 1;
        }
        let cols = self.cols_for(count);
        (count as i32 + cols - 1) / cols
    }

    fn cell_w(self, cols: i32) -> f32 {
        let cols = cols.max(self.cols);
        (PICK_BASE_W - 2.0 * PICK_MARGIN_X - (cols - 1) as f32 * PICK_GAP) / cols as f32
    }

    fn cell_size(self, count: usize) -> (i32, i32) {
        let width = self.cell_w(self.cols_for(count)).round();
        (pti(width), pti((width / self.aspect).round()))
    }

    fn width(self, count: usize) -> f32 {
        let cols = self.cols_for(count);
        2.0 * PICK_MARGIN_X + cols as f32 * self.cell_w(cols) + (cols - 1) as f32 * PICK_GAP
    }

    fn height(self, count: usize) -> f32 {
        let rows = self.rows(count);
        let cell_h = self.cell_w(self.cols_for(count)) / self.aspect;
        PICK_GRID_TOP + rows as f32 * cell_h + (rows - 1) as f32 * PICK_GAP + PICK_FOOTER_H
    }

    fn canvas(self, count: usize) -> (i32, i32) {
        (
            pti(self.width(count).round()),
            pti(self.height(count).round()),
        )
    }

    fn cell_rect(self, index: usize, count: usize) -> (i32, i32, i32, i32) {
        if count == 0 || index >= count {
            return (0, 0, 0, 0);
        }
        let cols = self.cols_for(count);
        let row = index as i32 / cols;
        let column = index as i32 % cols;
        let mut in_row = count as i32 - row * cols;
        if in_row > cols {
            in_row = cols;
        }
        let gap = pti(PICK_GAP);
        let (cw, ch) = self.cell_size(count);
        let step_x = cw + gap;
        let step_y = ch + gap;
        let offset = (cols - in_row) * step_x / 2;
        let x = pti(PICK_MARGIN_X) + offset + column * step_x;
        let y = pti(PICK_GRID_TOP) + row * step_y;
        (x, y, cw, ch)
    }
}

fn pick_ground(kit: &CanvasKit<'_>, width: f32, height: f32) {
    let area = Rect::from_xywh(0.0, 0.0, width, height);
    kit.fill_rect(area, PICK_GROUND);
}

fn pick_head(kit: &CanvasKit<'_>, width: f32, title: &str, note: &str, hint: &str) {
    let margin = pt(PICK_MARGIN_X);
    let head_style = wall_text(46.0, PICK_TEXT_MAIN);
    let note_style = wall_text(24.0 * 0.93, PICK_TEXT_DIM);
    let hint_style = wall_text(24.0 * 0.93, PICK_TEXT_DIM);
    let hint_width = sketch::text_width(kit, &hint_style, hint);
    let max_width = width - margin - margin - hint_width - pt(24.0);
    let title = sketch::ellipsize(kit, &head_style, title, max_width.max(0.0));
    sketch::text(kit, &head_style, &title, margin, pt(126.0), PICK_TEXT_MAIN);
    let note = sketch::ellipsize(kit, &note_style, note, max_width.max(0.0));
    sketch::text(kit, &note_style, &note, margin, pt(172.0), PICK_TEXT_DIM);
    if !hint.is_empty() {
        sketch::text_right(
            kit,
            &hint_style,
            hint,
            width - pt(PICK_MARGIN_X),
            pt(126.0),
            PICK_TEXT_DIM,
        );
    }
}

fn pick_footer(kit: &CanvasKit<'_>, width: f32, height: f32, foot: &str) {
    let bottom = height - pt(PICK_FOOTER_H);
    let margin = pt(PICK_MARGIN_X);
    let right = width - margin;
    let rule = pt(2.0).max(1.0);
    let y = bottom + pt(44.0);
    kit.fill_rect(Rect::from_xywh(margin, y, right - margin, rule), PICK_RULE);
    if foot.is_empty() {
        return;
    }
    let style = wall_text(24.0 * 0.93, PICK_TEXT_DIM);
    let text = sketch::ellipsize(kit, &style, foot, right - margin);
    sketch::text(
        kit,
        &style,
        &text,
        margin,
        bottom + pt(96.0),
        PICK_TEXT_DIM,
    );
}

fn pick_badge(kit: &CanvasKit<'_>, x: i32, y: i32, cw: i32, ch: i32, index: i32) {
    let text = index.to_string();
    let digits = text.chars().count() as i32;
    let height = ch * 190 / 1000;
    let width = ((digits as f32 * 0.34).max(0.56) * height as f32).round() as i32;
    let pad = ch * 22 / 1000;
    let x0 = (x + cw - pad - width) as f32;
    let y0 = (y + ch - pad - height) as f32;
    sketch::fill_round(
        kit,
        Rect::from_xywh(x0, y0, width as f32, height as f32),
        height as f32 * 0.22,
        PICK_CHIP,
    );
    let size = height as f32 * 0.62;
    sketch::text_center(
        kit,
        &wall_number(size, PICK_TEXT_MAIN),
        &text,
        x0 + width as f32 / 2.0,
        y0 + height as f32 / 2.0 + size * 0.36,
        PICK_TEXT_MAIN,
    );
}

fn pick_cell(kit: &CanvasKit<'_>, rect: (i32, i32, i32, i32), key: &str, index: i32, inner: f32) {
    let (x, y, cw, ch) = rect;
    if cw <= 0 || ch <= 0 {
        return;
    }
    let radius = ch as f32 * 0.09;
    kit.rrect_fill(
        Rect::from_xywh(x as f32, y as f32, cw as f32, ch as f32),
        radius,
        PICK_PLATE,
    );
    let inner_w = cw as f32 * inner;
    let inner_h = ch as f32 * inner;
    if key.is_empty() {
        let area = Rect::from_xywh(x as f32, y as f32, inner_w, inner_h);
        kit.rrect_fill(area, 0.0, PICK_RULE);
    } else {
        let size = kit
            .asset(key)
            .ok()
            .and_then(|texture| texture.dimensions());
        match size {
            Some((iw, ih)) if iw > 0 && ih > 0 => {
                let k = (inner_w / iw as f32).min(inner_h / ih as f32);
                let w = (iw as f32 * k).round();
                let h = (ih as f32 * k).round();
                let ox = x + (cw - w as i32) / 2;
                let oy = y + (ch - h as i32) / 2;
                let _ = kit.draw_asset(key, Rect::from_xywh(ox as f32, oy as f32, w, h), 0.0);
            }
            _ => {
                let area = Rect::from_xywh(x as f32, y as f32, inner_w, inner_h);
                kit.rrect_fill(area, 0.0, PICK_RULE);
            }
        }
    }
    pick_badge(kit, x, y, cw, ch, index);
}

fn paint_wall(
    kit: &CanvasKit<'_>,
    wall: PickWall,
    title: &str,
    note: &str,
    hint: &str,
    foot: &str,
    cells: &[(String, i32)],
) {
    let count = cells.len();
    let (width, height) = wall.canvas(count);
    let width = width as f32;
    let height = height as f32;
    pick_ground(kit, width, height);
    pick_head(kit, width, title, note, hint);
    for (index, (key, number)) in cells.iter().enumerate() {
        pick_cell(kit, wall.cell_rect(index, count), key, *number, wall.inner);
    }
    pick_footer(kit, width, height, foot);
}

#[derive(Debug, Clone)]
pub struct CharCell {
    pub name: String,
    pub label: String,
    pub thumb: String,
    pub art: String,
    pub unlocked: bool,
}

impl CharCell {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let thumb = format!("char_thumbs/{name}.png");
        let art = format!("characters/{name}.png");
        Self {
            label: name.clone(),
            name,
            thumb,
            art,
            unlocked: true,
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_thumb(mut self, key: impl Into<String>) -> Self {
        self.thumb = key.into();
        self
    }

    pub fn with_art(mut self, key: impl Into<String>) -> Self {
        self.art = key.into();
        self
    }

    pub fn with_unlocked(mut self, unlocked: bool) -> Self {
        self.unlocked = unlocked;
        self
    }

    fn image_key(&self) -> String {
        if !self.thumb.is_empty() {
            self.thumb.clone()
        } else {
            self.art.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct CharInput {
    pub title: String,
    pub subtitle: String,
    pub theme: Theme,
    pub cells: Vec<CharCell>,
    pub group: String,
    pub note: String,
}

impl CharInput {
    pub fn new() -> Self {
        Self {
            title: CardKind::Char.label().to_string(),
            subtitle: String::new(),
            theme: Theme::official(),
            cells: Vec::new(),
            group: String::new(),
            note: String::new(),
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    pub fn group_text(&self) -> String {
        if self.group.trim().is_empty() {
            String::from("全部立绘")
        } else {
            self.group.clone()
        }
    }

    pub fn unlocked_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.unlocked).count()
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn with_cell(mut self, cell: CharCell) -> Self {
        self.cells.push(cell);
        self
    }

    pub fn with_cells(mut self, cells: Vec<CharCell>) -> Self {
        self.cells = cells;
        self
    }
}

impl Default for CharInput {
    fn default() -> Self {
        Self::new().with_subtitle("角色立绘一览")
    }
}

#[derive(Debug, Clone)]
pub struct BannerCell {
    pub key: String,
    pub label: String,
    pub unlocked: bool,
}

impl BannerCell {
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        let label = key
            .rsplit('/')
            .next()
            .unwrap_or(&key)
            .trim_end_matches(".png")
            .to_string();
        Self {
            key,
            label,
            unlocked: true,
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn with_unlocked(mut self, unlocked: bool) -> Self {
        self.unlocked = unlocked;
        self
    }

    pub fn is_course(&self) -> bool {
        self.label.starts_with("course_")
    }

    pub fn is_online(&self) -> bool {
        self.label.starts_with("online_")
    }
}

#[derive(Debug, Clone)]
pub struct BannerInput {
    pub title: String,
    pub subtitle: String,
    pub theme: Theme,
    pub cells: Vec<BannerCell>,
    pub group: String,
    pub note: String,
}

impl BannerInput {
    pub fn new() -> Self {
        Self {
            title: CardKind::Banner.label().to_string(),
            subtitle: String::new(),
            theme: Theme::official(),
            cells: Vec::new(),
            group: String::new(),
            note: String::new(),
        }
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    pub fn group_text(&self) -> String {
        if self.group.trim().is_empty() {
            String::from("全部横幅")
        } else {
            self.group.clone()
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn with_cell(mut self, cell: BannerCell) -> Self {
        self.cells.push(cell);
        self
    }

    pub fn with_cells(mut self, cells: Vec<BannerCell>) -> Self {
        self.cells = cells;
        self
    }

    pub fn course_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.is_course()).count()
    }

    pub fn online_count(&self) -> usize {
        self.cells.iter().filter(|cell| cell.is_online()).count()
    }
}

impl Default for BannerInput {
    fn default() -> Self {
        Self::new().with_subtitle("资料卡横幅一览")
    }
}

#[derive(Debug, Clone)]
pub struct ThemeEntry {
    pub name: String,
    pub label: String,
    pub number: i32,
    pub preview: Option<String>,
    pub active: bool,
}

impl ThemeEntry {
    pub fn new(name: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            number: 0,
            preview: None,
            active: false,
        }
    }

    pub fn with_number(mut self, number: i32) -> Self {
        self.number = number;
        self
    }

    pub fn with_preview(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() {
            self.preview = Some(key);
        }
        self
    }

    pub fn with_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ThemeSection {
    pub label: String,
    pub aspect: f32,
    pub entries: Vec<ThemeEntry>,
}

impl ThemeSection {
    pub fn new(label: impl Into<String>, aspect: f32) -> Self {
        Self {
            label: label.into(),
            aspect,
            entries: Vec::new(),
        }
    }

    pub fn with_entries(mut self, entries: Vec<ThemeEntry>) -> Self {
        self.entries = entries;
        self
    }
}

#[derive(Debug, Clone)]
pub struct ThemeInput {
    pub title: String,
    pub subtitle: String,
    pub hint: String,
    pub theme: Theme,
    pub sections: Vec<ThemeSection>,
    pub note: String,
}

impl ThemeInput {
    pub fn new() -> Self {
        Self {
            title: String::from("出图主题"),
            subtitle: String::new(),
            hint: String::new(),
            theme: Theme::official(),
            sections: Vec::new(),
            note: String::new(),
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn with_sections(mut self, sections: Vec<ThemeSection>) -> Self {
        self.sections = sections;
        self
    }

    pub fn active_name(&self) -> String {
        self.sections
            .iter()
            .flat_map(|section| section.entries.iter())
            .find(|entry| entry.active)
            .map(|entry| entry.label.clone())
            .unwrap_or_else(|| self.theme.label.to_string())
    }
}

impl Default for ThemeInput {
    fn default() -> Self {
        Self::new().with_subtitle("主题一览")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(all(test, feature = "visual-tests"))]
    use crate::cards::harness::{self, Harness, Pixels};

    use super::banner::{PICK_WIDE};
    use super::character::{PICK_SQUARE};
    use super::me::{
        SCATTER_SPAN_MIN, board_cells, board_list_layout, board_note, board_title, change_note,
        fmt_datetime, gap_label, gap_text, gap_to_prev, scatter_filled, scatter_tag_clear,
        scatter_window, signed_gap,
    };
    #[cfg(all(test, feature = "visual-tests"))]
    use super::me::{band_loss_text, band_main_loss, bands_note, diff_ink, scatter_domain, scatter_in_range, scatter_points};

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_168(actual: [u8; 4], expect: [u8; 3]) -> bool {
        actual[..3]
            .iter()
            .zip(expect)
            .all(|(a, e)| (*a as i32 - i32::from(e)).abs() <= 28)
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_169(input: &MeInput) -> Pixels {
        let app = Harness::new();
        let bytes = app.render(request(input), |kit| paint(kit, input));
        harness::decode(&bytes).expect("档案图必须可解码")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_170(input: &CharInput) -> Pixels {
        let app = Harness::new();
        let bytes = app.render(char_request(input), |kit| paint_char(kit, input));
        harness::decode(&bytes).expect("立绘图必须可解码")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_171(input: &BannerInput) -> Pixels {
        let app = Harness::new();
        let bytes = app.render(banner_request(input), |kit| paint_banner(kit, input));
        harness::decode(&bytes).expect("横幅图必须可解码")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_172(input: &ThemeInput) -> Pixels {
        let app = Harness::new();
        let bytes = app.render(theme_request(input), |kit| paint_theme(kit, input));
        harness::decode(&bytes).expect("主题图必须可解码")
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_173(pixels: &Pixels, x: u32, y: u32, w: u32, h: u32) -> f64 {
        pixels.ink_ratio(x, y, w, h, 1)
    }

    fn case_174() -> MeInput {
        let curve = MeCurve {
            points: (0..40)
                .map(|index| MeCurvePoint {
                    at: 1_700_000_000 + index * 86_400,
                    ptt: 12.0 + index as f64 * 0.01,
                })
                .collect(),
            peak: 12.39,
            peak_at: Some(1_700_000_000 + 39 * 86_400),
            recent7: Some(0.07),
            recent30: Some(0.21),
            records30: Some(12),
            first: Some(1_700_000_000),
            last: Some(1_700_000_000 + 39 * 86_400),
        };
        let kinds = [
            Difficulty::Beyond,
            Difficulty::Eternal,
            Difficulty::Future,
            Difficulty::Present,
            Difficulty::Past,
        ];
        let bands: Vec<MeBand> = kinds
            .iter()
            .enumerate()
            .map(|(index, kind)| {
                let mut band = MeBand::new(*kind);
                band.played = 40 - index as i32 * 4;
                band.total = 48;
                band.cleared = 30 - index as i32 * 3;
                band.full_combo = 18 - index as i32 * 2;
                band.pm = 8 - index as i32;
                band.ex_plus = 14 - index as i32;
                band.ex = 22 - index as i32;
                band.loss_played = 1234.567 + index as f64 * 1000.0;
                band.loss_total = 2345.678 + index as f64 * 2000.0;
                band
            })
            .collect();
        let scatter = MeScatter {
            bins: (0..40)
                .map(|index| MeBin {
                    constant: 8.0 + index as f64 * 0.1,
                    low: 9.0 + index as f64 * 0.05,
                    high: 9.5 + index as f64 * 0.08,
                    avg: 9.2 + index as f64 * 0.06,
                    count: 3,
                })
                .collect(),
            max_ptt: 12.6,
            avg_ptt: Some(10.9),
            ability: Some(11.4),
        };
        let board = MeBoard {
            total: 2048,
            gap: None,
            metric: BoardMetric::Loss,
            rows: (1..=16)
                .map(|rank| MeBoardRow {
                    rank,
                    name: format!("玩家{rank}"),
                    avatar: None,
                    ptt: Some(13.0 - rank as f64 * 0.05),
                    loss: Some(1400.0 + rank as f64 * 7.5),
                    rating_frame: Some(6),
                    rating_accent: Some(4),
                    global_rank: None,
                    me: rank == 14,
                })
                .collect(),
        };
        let changes: Vec<MeChange> = (0..6)
            .map(|index| MeChange {
                title: format!("曲目 {index}"),
                diff: String::from("FTR"),
                old_score: if index == 0 { None } else { Some(9_800_000) },
                new_score: 9_900_000 + index,
                at: Some(1_700_000_000 + index * 3600),
                jacket: None,
            })
            .collect();
        MeInput::new(PlayerBadge::new("Afkeru").with_ptt(12.41).with_star(6))
            .with_curve(curve)
            .with_bands(bands)
            .with_scatter(scatter)
            .with_board(board)
            .with_changes(changes)
            .with_rating(6, 4)
    }

    #[cfg(all(test, feature = "visual-tests"))]
    fn case_175() -> (Vec<ScatterPoint>, f64, f64, f64, f64) {
        let input = case_174();
        let scatter = input.scatter_ref().expect("夹具要有散点");
        let all = scatter_points(scatter);
        let (start, end) = scatter_domain(&all, scatter.ability);
        let points = scatter_in_range(&all, start);
        let filled = scatter_filled(&points);
        let (lo, hi) = scatter_window(&filled);
        (filled, start, end, lo, hi)
    }

    #[test]
    fn case_176() {
        let 空桶 = ScatterPoint {
            constant: 6.0,
            low: 0.0,
            best: 0.0,
            avg: 0.0,
            count: 0,
        };
        let 低桶 = ScatterPoint {
            constant: 8.0,
            low: 8.4,
            best: 9.1,
            avg: 8.7,
            count: 5,
        };
        let 高桶 = ScatterPoint {
            constant: 11.9,
            low: 11.2,
            best: 12.6,
            avg: 11.9,
            count: 5,
        };
        let points = vec![空桶, 低桶, 高桶];
        let filled = scatter_filled(&points);
        assert_eq!(filled.len(), 2, "没打过的桶不进纵轴窗口");
        let (lo, hi) = scatter_window(&filled);
        assert!(lo >= 8.0, "不再从 0.00 起步，实际 {lo}");
        assert!(hi > 12.6, "最高点之上要留余量，实际 {hi}");
        assert!(hi - lo >= SCATTER_SPAN_MIN - 1e-9, "跨度保底 {SCATTER_SPAN_MIN}");
        assert_eq!(lo * 2.0, (lo * 2.0).round(), "下限落在 0.5 的格子上");
        assert_eq!(hi * 2.0, (hi * 2.0).round(), "上限落在 0.5 的格子上");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_177() {
        let (filled, start, end, lo, hi) = case_175();
        let pixels = case_169(&case_174());
        let point = filled.last().expect("至少要有一个桶");
        let x = 722.0 + (1294.0 - 722.0) * ((point.constant - start) / (end - start)) as f32;
        let y_of = |value: f64| 375.0 - 200.0 * ((value - lo) / (hi - lo)) as f32;
        let mid = (y_of(point.best) + y_of(point.low)) / 2.0;
        let center = pixels.at(px(x) as u32, px(mid) as u32);
        assert!(center[0] < 240, "发挥区间胶囊要盖在纸面上，实际 {center:?}");
        let mut wide = 0;
        for dx in -14..=14 {
            let sample = pixels.at((px(x) as i32 + dx) as u32, px(mid) as u32);
            if sample[0] < 240 {
                wide += 1;
            }
        }
        assert!((8..=18).contains(&wide), "胶囊宽约 12 设备像素，实际 {wide}");
        let best = pixels.at(px(x) as u32, px(y_of(point.best)) as u32);
        assert!(best[0] < 120, "最高点是一枚深色菱形，实际 {best:?}");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_178() {
        let (_, start, end, lo, hi) = case_175();
        let pixels = case_169(&case_174());
        let 虚线 = |x: u32, y: u32| {
            let sample = pixels.at(x, y);
            (sample[0] as i32 - 0xB5).abs() <= 14
                && (sample[1] as i32 - 0xAD).abs() <= 14
                && (sample[2] as i32 - 0x9D).abs() <= 14
        };
        let y_of = |value: f64| 375.0 - 200.0 * ((value - lo) / (hi - lo)) as f32;
        let y = px(y_of(10.9)) as u32;
        let mut across = 0;
        for x in px(722.0) as u32..px(1294.0) as u32 {
            if (y - 3..=y + 3).any(|row| 虚线(x, row)) {
                across += 1;
            }
        }
        assert!(across >= 120, "均值横虚线要横穿绘图区，实际 {across} 列");
        let ability = 11.4;
        let x = px(722.0 + (1294.0 - 722.0) * ((ability - start) / (end - start)) as f32) as u32;
        let mut down = 0;
        for row in px(175.0) as u32..px(375.0) as u32 {
            if (x - 3..=x + 3).any(|col| 虚线(col, row)) {
                down += 1;
            }
        }
        assert!(down >= 60, "能力定数是一条竖虚线，实际 {down} 行");
    }

    #[test]
    fn case_179() {
        assert!(scatter_tag_clear(&[], 0.0, 0.0, 10.0), "附近没点就不用让");
        let anchors = vec![(100.0_f32, 50.0_f32)];
        assert!(
            !scatter_tag_clear(&anchors, 90.0, 40.0, 30.0),
            "标签框压到点时要换边"
        );
        assert!(
            scatter_tag_clear(&anchors, 90.0, 80.0, 30.0),
            "错开纵向就还是安全的"
        );
    }

    #[test]
    fn case_180() {
        let input = case_174();
        assert_eq!(size_of(&input), (2800, 1820));
        let request = request(&input);
        assert_eq!((request.width, request.height), (2800, 1820));
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_181() {
        let pixels = case_169(&case_174());
        let paper = pixels.at(4, 4);
        assert!(case_168(paper, [0xF6, 0xF3, 0xED]), "底纸是米白宣纸：{paper:?}");
        let rule = pixels.at(200, 212);
        assert!(case_168(rule, [0x25, 0x24, 0x21]), "刊头粗线在 105×2 处：{rule:?}");
        let hairline = pixels.at(200, 221);
        assert!(case_168(hairline, [0xC7, 0xC0, 0xB2]), "细线在粗线下方 5px 处：{hairline:?}");
        assert!(case_173(&pixels, 100, 100, 400, 60) > 0.01, "标题必须画出来");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_182() {
        let pixels = case_169(&case_174());
        assert!(
            case_173(&pixels, 120, 340, 1100, 250) > 0.02,
            "曲线绘图区必须有墨"
        );
        assert!(
            case_173(&pixels, 1150, 330, 180, 260) > 0.01,
            "纵轴刻度右对齐在 650×2 那一列"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_183() {
        let pixels = case_169(&case_174());
        let byd = diff_ink("BYD");
        let chip = pixels.at(170, 845);
        assert!(
            case_168(chip, [byd.r, byd.g, byd.b]),
            "第一行是 BYD 的块（难度从高到低）：{chip:?}"
        );
        let ftr = diff_ink("FTR");
        let last = pixels.at(170, 1020);
        assert!(
            case_168(last, [ftr.r, ftr.g, ftr.b]),
            "最后一行是 FTR 的块（PST/PRS 不上卡）：{last:?}"
        );
        let bar = pixels.at(260, 860);
        assert_ne!(bar[..3], [0xE6, 0xE1, 0xD6], "分段条盖住底槽");
        assert!(
            case_173(&pixels, 100, 820, 1200, 400) > 0.05,
            "三行内容都要有墨"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_184() {
        let pixels = case_169(&case_174());
        let frame = pixels.at(120, 1372);
        assert!(case_168(frame, [0xDB, 0xD7, 0xCD]), "微卡外框在 60×2 / 686×2：{frame:?}");
        let second = pixels.at(120 + 600, 1372);
        assert!(case_168(second, [0xE2, 0xDE, 0xD7]), "第二列微卡隔 300×2：{second:?}");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_185() {
        let pixels = case_169(&case_174());
        assert!(
            case_173(&pixels, 1432, 350, 1100, 480) > 0.02,
            "散布图必须有东西"
        );
    }

    #[test]
    fn case_186() {
        let mut rows: Vec<MeBoardRow> = (1..=16)
            .map(|rank| MeBoardRow {
                rank,
                name: format!("玩家{rank}"),
                me: rank == 3,
                ..MeBoardRow::default()
            })
            .collect();
        rows.insert(
            3,
            MeBoardRow {
                rank: 3,
                name: String::from("玩家3"),
                me: true,
                ..MeBoardRow::default()
            },
        );
        let board = MeBoard { total: 100, rows, ..MeBoard::default() };
        assert!(board_list_layout(&board));
        let cells = board_cells(&board);
        assert_eq!(cells.len(), 15, "名录版式铺满 3×5");
        assert!(
            cells.iter().filter(|row| row.me).count() == 1,
            "同一个人只留一格"
        );
        assert!(cells.iter().all(|row| row.rank > 0), "不留空位");
    }

    #[test]
    fn case_187() {
        let rows: Vec<MeBoardRow> = (1..=20)
            .map(|rank| MeBoardRow {
                rank,
                name: format!("玩家{rank}"),
                me: rank == 17,
                ptt: None,
                ..MeBoardRow::default()
            })
            .collect();
        let board = MeBoard { total: 2048, rows, ..MeBoard::default() };
        assert!(!board_list_layout(&board));
        let cells = board_cells(&board);
        assert_eq!(cells.len(), 14, "对比版式 12 + 2");
        assert_eq!(cells[11].rank, 12, "前十二名一摞");
        assert_eq!(cells[12].rank, 16, "第十三格是我上一位");
        assert_eq!(cells[13].rank, 17, "第十四格是我");
        assert!(gap_to_prev(&board).is_none(), "没有潜力值就没有差值");
    }

    #[test]
    fn case_188() {
        let wall = PICK_SQUARE;
        assert_eq!(
            wall.canvas(8),
            (2016, pti((236.0f32 + 155.75 + 120.0).round()))
        );
        let (cw, ch) = wall.cell_size(8);
        assert_eq!((cw, ch), (218, 218), "方图格子是正方形");
        assert_eq!(wall.cell_rect(0, 8), (67, 330, 218, 218));
        assert_eq!(
            wall.cell_rect(1, 8).0,
            67 + 218 + 20,
            "格子间距 14×1.4 取整"
        );
    }

    #[test]
    fn case_189() {
        let wall = PICK_WIDE;
        let (cw, ch) = wall.cell_size(9);
        assert_eq!(cw, 615);
        assert_eq!(ch, pti((439.0f32 / 4.2).round()));
        assert_eq!(wall.canvas(9).0, 2016);
        let rect = wall.cell_rect(8, 9);
        assert_eq!(rect.2, cw);
        assert!(rect.1 > 330, "最后一行在网格下方");
    }

    #[test]
    fn case_190() {
        let (width, height) = theme_size(&ThemeInput::default());
        assert_eq!(width, 2016);
        assert_eq!(height, pti(236.0) + pti(120.0));
        let single = theme_size(&ThemeInput::new().with_sections(vec![
            ThemeSection::new("分类", 0.853).with_entries(
                (0..5)
                    .map(|index| ThemeEntry::new("default", format!("主题{index}")))
                    .collect(),
            ),
        ]))
        .1;
        assert!(single > height, "有分类就要撑高画布");
        let wrapped = theme_size(&ThemeInput::new().with_sections(vec![
            ThemeSection::new("分类", 0.853).with_entries(
                (0..6)
                    .map(|index| ThemeEntry::new("default", format!("主题{index}")))
                    .collect(),
            ),
        ]))
        .1;
        assert!(wrapped > single, "第六个必须换行");
        let wide = theme_size(&ThemeInput::new().with_sections(vec![
            ThemeSection::new("分类", 1.512).with_entries(
                (0..5)
                    .map(|index| ThemeEntry::new("default", format!("主题{index}")))
                    .collect(),
            ),
        ]))
        .1;
        assert!(wide < single, "横版页面按自己的比例出图，不该被竖版撑高");
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_191() {
        let 立绘 = case_170(&CharInput::new());
        assert!(!立绘.blank() || 立绘.width == 2016);
        let 横幅 = case_171(&BannerInput::new());
        assert!(!横幅.blank() || 横幅.width == 2016);
        let 主题 = case_172(&ThemeInput::new());
        assert_eq!(主题.width, 2016);
        let me_picture = case_169(&MeInput::new(PlayerBadge::new("")));
        assert_eq!((me_picture.width, me_picture.height), (2800, 1820));
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_192() {
        let cells: Vec<CharCell> = (0..9)
            .map(|index| CharCell {
                name: "超长名字".repeat(12),
                label: String::new(),
                thumb: format!("不存在/缺失_{index}.png"),
                art: String::new(),
                unlocked: false,
            })
            .collect();
        let input = CharInput::new()
            .with_title("角色立绘一览".repeat(8))
            .with_cells(cells);
        let pixels = case_170(&input);
        assert_eq!(pixels.width, 2016);

        let banner = BannerInput::new()
            .with_cells(vec![BannerCell::new("缺失/横幅.png")])
            .with_note("页脚小注");
        let pixels = case_171(&banner);
        assert_eq!(pixels.width, 2016);

        let theme = ThemeInput::new()
            .with_sections(vec![
                ThemeSection::new("SCORE", 1.512).with_entries(vec![
                    ThemeEntry::new("default", "默认主题")
                        .with_number(0)
                        .with_active(true),
                    ThemeEntry::new("arknights", "明日方舟")
                        .with_number(1)
                        .with_preview("previews/score-arknights.jpg"),
                ]),
            ])
            .with_note("页脚");
        let pixels = case_172(&theme);
        assert_eq!(pixels.width, 2016);
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_193() {
        let input = MeInput::new(PlayerBadge::new("空档案"));
        let pixels = case_169(&input);
        assert_eq!((pixels.width, pixels.height), (2800, 1820));
        assert!(
            case_173(&pixels, 120, 140, 1200, 1200) > 0.0,
            "五张卡的空态都要有字"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_194() {
        let 名录: Vec<MeBoardRow> = (1..=5)
            .map(|rank| MeBoardRow {
                rank,
                name: format!("玩家{rank}"),
                me: rank == 3,
                ..MeBoardRow::default()
            })
            .collect();
        let pixels = case_169(&case_174().with_board(MeBoard {
            total: 5,
            rows: 名录,
            ..MeBoard::default()
        }));
        assert!(
            case_173(&pixels, 1420, 1040, 1260, 700) > 0.01,
            "名录必须画在榜面里"
        );
    }

    #[cfg(all(test, feature = "visual-tests"))]
    #[test]
    fn case_195() {
        let mut ftr = MeBand::new(Difficulty::Future);
        ftr.played = 10;
        ftr.total = 100;
        ftr.cleared = 10;
        ftr.full_combo = 6;
        ftr.pm = 3;
        ftr.ex = 9;
        ftr.ex_plus = 4;
        ftr.loss_played = 1234.567;
        ftr.loss_total = 2345.678;
        assert_eq!(band_loss_text(&ftr), "1234.567 / 2345.678");
        assert_eq!(band_loss_text(&MeBand::new(Difficulty::Past)), "NONE / NONE");
        assert_eq!(
            band_loss_text(&MeBand::new(Difficulty::Present)),
            "NONE / NONE"
        );
        let mut unplayed = MeBand::new(Difficulty::Beyond);
        unplayed.loss_total = 800.0;
        assert_eq!(
            band_loss_text(&unplayed),
            "NONE / 800.000",
            "主难一局没打时 已游玩失分 写 NONE, 不写 0.000"
        );
        assert_eq!(
            band_main_loss(&[&ftr, &MeBand::new(Difficulty::Past)]),
            (1234.567, 2345.678)
        );

        let ins = MeBand::new(Difficulty::Ins);
        assert_eq!(ins.name, "INS", "Inscribed 要显示成 INS");
        assert!(ins.counts_loss(), "INS 属于主难, 要计入表头失分");
        assert!(MeBand::new(Difficulty::Beyond).counts_loss());
        assert!(MeBand::new(Difficulty::Eternal).counts_loss());

        let input = case_174().with_bands(vec![ftr.clone(), MeBand::new(Difficulty::Present)]);
        let note = bands_note(&input);
        assert!(note.contains("PM中小P总量"), "表头要写 PM 中小P总量: {note}");
        assert!(
            note.contains("主难已玩总LS 1234.567"),
            "表头要写主难已玩失分: {note}"
        );
        assert!(
            note.contains("主难全曲总LS 2345.678"),
            "表头要写主难全曲失分: {note}"
        );

        let pixels = case_169(&input);
        let groove = [0xE6u8, 0xE1, 0xD6];
        let bar_x = |x: f32| (x * ME_K) as u32;
        let mid = ((414.0 + 12.0 + 4.0) * ME_K) as u32;
        assert_ne!(
            pixels.at(bar_x(124.0), mid)[..3],
            groove[..],
            "分母是曲库总数, 已玩的那一截仍要画出来"
        );
        for x in bar_x(130.0)..bar_x(205.0) {
            assert_eq!(
                pixels.at(x, mid)[..3],
                groove[..],
                "分母是曲库总数: 100 张里只玩了 10 张, 其余是底槽"
            );
        }
        let fresh = case_169(&case_174().with_bands(vec![MeBand::new(Difficulty::Future)]));
        for x in bar_x(121.0)..bar_x(205.0) {
            assert_eq!(
                fresh.at(x, mid)[..3],
                groove[..],
                "一条都没记录时进度条应当是空的"
            );
        }
    }

    #[test]
    fn case_196() {
        let change = MeChange {
            title: String::from("Testify"),
            diff: String::from("FTR"),
            old_score: Some(9_800_000),
            new_score: 9_850_000,
            at: Some(1_762_592_000),
            jacket: None,
        };
        let note = change_note(&change);
        assert_eq!(
            note,
            format!(
                "from {}  ·  {}",
                sketch::thousands(9_800_000),
                fmt_datetime(1_762_592_000)
            )
        );
        assert!(
            note.contains(':'),
            "最近变化要精确到几点几分: {note}"
        );
        let fresh = MeChange {
            old_score: None,
            ..change.clone()
        };
        assert!(change_note(&fresh).starts_with("NEW RECORD"));
        let undated = MeChange { at: None, ..change };
        assert_eq!(
            change_note(&undated),
            format!("from {}", sketch::thousands(9_800_000))
        );
    }
    #[test]
    fn gap_to_prev_measures_the_loss_gap() {
        let row = |rank: i32, loss: Option<f64>, me: bool| MeBoardRow {
            rank,
            loss,
            me,
            ..MeBoardRow::default()
        };
        let backend = MeBoard {
            total: 100,
            gap: Some(120.0),
            metric: BoardMetric::Loss,
            rows: vec![row(12, Some(1420.0), true)],
        };
        assert_eq!(gap_to_prev(&backend), Some(120.0), "后端给出的差直接采信");
        let local = MeBoard {
            total: 100,
            gap: None,
            metric: BoardMetric::Loss,
            rows: vec![
                row(1, Some(1180.5), false),
                row(10, Some(1300.0), false),
                row(12, Some(1420.0), true),
            ],
        };
        let gap = gap_to_prev(&local).expect("后端缺差值时按行补算");
        assert!((gap - 120.0).abs() < 1e-9, "距上一位 {gap}");
        let missing = MeBoard {
            total: 100,
            gap: None,
            metric: BoardMetric::Loss,
            rows: vec![row(10, None, false), row(12, Some(1420.0), true)],
        };
        assert_eq!(gap_to_prev(&missing), None, "上一位没有 LS 就不许编差值");
    }

    #[test]
    fn cn_board_measures_the_ptt_gap_and_names_the_metric() {
        let row = |rank: i32, ptt: Option<f64>, loss: Option<f64>, me: bool| MeBoardRow {
            rank,
            ptt,
            loss,
            me,
            ..MeBoardRow::default()
        };
        let tied = MeBoard {
            total: 100,
            gap: None,
            metric: BoardMetric::Ptt,
            rows: vec![
                row(1, Some(13.448), Some(1180.5), false),
                row(2, Some(13.401), Some(1300.0), false),
                row(3, Some(13.401), Some(1420.0), true),
            ],
        };
        assert_eq!(
            gap_to_prev(&tied),
            Some(0.0),
            "同真实 PTT 时差值必须为 0，低失分排在前面"
        );
        assert_eq!(
            board_note(&tied),
            "共 100 人上榜  ·  距上一位 PTT 0.000"
        );
        let behind = MeBoard {
            rows: vec![
                row(1, Some(13.448), Some(1180.5), false),
                row(2, Some(13.395), Some(1420.0), true),
            ],
            ..tied
        };
        let gap = gap_to_prev(&behind).expect("国服按真实 PTT 补算差值");
        assert!((gap + 0.053).abs() < 1e-9, "国服差值必须是真实 PTT 差值: {gap}");
        assert_eq!(gap_text(BoardMetric::Ptt, gap), "0.053", "国服 PTT 差距不显示负号");
        assert_eq!(
            board_note(&MeBoard { gap: Some(gap), ..behind }),
            "共 100 人上榜  ·  距上一位 PTT 0.053"
        );
        assert_eq!(board_title(BoardMetric::Ptt), "全站 PTT 排行");
        assert_eq!(gap_label(BoardMetric::Ptt), "PTT GAP");
        assert_eq!(board_title(BoardMetric::Loss), "全站排行");
        assert_eq!(gap_label(BoardMetric::Loss), "GAP");
        assert_eq!(signed_gap(0.0), "0.000", "零差值不许带正负号");
        assert_eq!(BoardMetric::of(Region::Cn), BoardMetric::Ptt);
        assert_eq!(BoardMetric::of(Region::Intl), BoardMetric::Loss);
    }
}

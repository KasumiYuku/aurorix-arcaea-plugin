use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::score::{self, paint_recent, paint_score, ScoreInput};
use aurorix_arcaea_plugin::cards::theme::{self, Theme};
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::domain::grade_of;
use aurorix_arcaea_plugin::Difficulty;
use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color, RenderRequest};

const OUT: &str = "/tmp/score_gauge_preview";

const SHEET_SCALE: f32 = 0.36;

const SHEET_COLS: i32 = 3;

const ZOOM: (f32, f32, f32, f32) = (610.0, 485.0, 100.0, 620.0);

const ZOOM_SCALE: f32 = 2.0;

const ZOOM_COLS: i32 = 6;

struct Scene {
    name: &'static str,
    recent: bool,
    input: ScoreInput,
}

fn scene(
    name: &'static str,
    recent: bool,
    health: Option<i32>,
    modifier: Option<i32>,
    clear_type: Option<i32>,
    score: i64,
    difficulty: Difficulty,
) -> Scene {
    let mut input = ScoreInput::new("Acheron", score)
        .with_badge(PlayerBadge::new("Afkeru").with_ptt(12.34))
        .with_theme(Theme::official())
        .with_song("acheron")
        .with_artist("sasakure.UK")
        .with_difficulty(difficulty, 10.4)
        .with_judgement(1043, 7, 1)
        .with_rating(12.6)
        .with_ptt(12.34);
    input.grade = grade_of(score);
    input.jacket = Some(String::from("jackets/acheron.jpg"));
    input.health = health;
    input.modifier = modifier;
    input.clear_type = clear_type;
    Scene {
        name,
        recent,
        input,
    }
}

fn scenes() -> Vec<Scene> {
    vec![
        scene(
            "01-intl-single-normal-clear",
            false,
            Some(85),
            Some(0),
            Some(1),
            9_912_345,
            Difficulty::Future,
        ),
        scene(
            "02-intl-single-pure-memory",
            false,
            Some(100),
            Some(0),
            Some(3),
            10_001_234,
            Difficulty::Future,
        ),
        scene(
            "03-intl-single-easy-clear",
            false,
            Some(92),
            Some(1),
            Some(4),
            9_880_120,
            Difficulty::Future,
        ),
        scene(
            "04-intl-single-hard-clear-low",
            false,
            Some(24),
            Some(2),
            Some(5),
            9_345_678,
            Difficulty::Future,
        ),
        scene(
            "05-intl-single-beyond",
            false,
            Some(76),
            Some(0),
            Some(1),
            9_876_543,
            Difficulty::Beyond,
        ),
        scene(
            "06-intl-recent-clear-no-health",
            true,
            None,
            None,
            Some(1),
            9_780_000,
            Difficulty::Future,
        ),
        scene(
            "07-intl-recent-lost-no-health",
            true,
            None,
            None,
            Some(0),
            8_950_000,
            Difficulty::Future,
        ),
        scene(
            "08-cn-recent-lost-health-50",
            true,
            Some(50),
            Some(0),
            Some(0),
            9_209_992,
            Difficulty::Future,
        ),
        scene(
            "09-cn-single-hard-lost-zero",
            false,
            Some(0),
            Some(2),
            Some(0),
            9_650_000,
            Difficulty::Future,
        ),
        scene(
            "10a-edge-69-below-clear-line",
            false,
            Some(69),
            Some(0),
            Some(0),
            9_700_000,
            Difficulty::Future,
        ),
        scene(
            "10b-edge-70-on-clear-line",
            false,
            Some(70),
            Some(0),
            Some(1),
            9_700_000,
            Difficulty::Future,
        ),
    ]
}

fn card_request(item: &Scene) -> RenderRequest {
    match item.recent {
        true => score::recent_request(&item.input),
        false => score::score_request(&item.input),
    }
}

fn paint(item: &Scene, kit: &CanvasKit<'_>) {
    match item.recent {
        true => paint_recent(kit, &item.input),
        false => paint_score(kit, &item.input),
    }
}

fn tile(
    item: &Scene,
    canvas: &aurorix_render::skia_safe::Canvas,
    context: &aurorix_render::RenderContext,
    rect: Rect,
    offset: (f32, f32),
    scale: f32,
) {
    canvas.save();
    canvas.clip_rect(rect, None, true);
    canvas.translate((rect.left(), rect.top()));
    canvas.scale((scale, scale));
    canvas.translate((-offset.0, -offset.1));
    let kit = CanvasKit::with_chain(canvas, context, theme::chain());
    paint(item, &kit);
    canvas.restore();
}

fn sheet(harness: &Harness, list: &[Scene]) {
    let cell_w = (score::CARD_WIDTH as f32 * SHEET_SCALE).round() as i32;
    let cell_h = (score::CARD_HEIGHT as f32 * SHEET_SCALE).round() as i32;
    let rows = (list.len() as i32 + SHEET_COLS - 1) / SHEET_COLS;
    let (grid_w, grid_h) = (cell_w * SHEET_COLS, cell_h * rows);
    let request = RenderRequest::new(grid_w, grid_h).with_quality(90);
    let bytes = harness
        .context()
        .draw(request, |canvas, context| {
            canvas.clear(Color::new(12, 14, 18, 255).to_skia());
            for (index, item) in list.iter().enumerate() {
                let (col, row) = (index as i32 % SHEET_COLS, index as i32 / SHEET_COLS);
                let left = (col * cell_w) as f32;
                let top = (row * cell_h) as f32;
                let rect = Rect::from_xywh(left, top, cell_w as f32, cell_h as f32);
                tile(item, canvas, context, rect, (0.0, 0.0), SHEET_SCALE);
            }
        })
        .expect("渲染总览图");
    std::fs::write(format!("{OUT}/sheet.png"), bytes.as_ref()).expect("写总览图");
}

fn zoom_sheet(harness: &Harness, list: &[Scene]) {
    let (zoom_x, zoom_y, zoom_w, zoom_h) = ZOOM;
    let cell_w = (zoom_w * ZOOM_SCALE).round() as i32;
    let cell_h = (zoom_h * ZOOM_SCALE).round() as i32;
    let rows = (list.len() as i32 + ZOOM_COLS - 1) / ZOOM_COLS;
    let request = RenderRequest::new(cell_w * ZOOM_COLS, cell_h * rows).with_quality(92);
    let bytes = harness
        .context()
        .draw(request, |canvas, context| {
            canvas.clear(Color::new(12, 14, 18, 255).to_skia());
            for (index, item) in list.iter().enumerate() {
                let (col, row) = (index as i32 % ZOOM_COLS, index as i32 / ZOOM_COLS);
                let left = (col * cell_w) as f32;
                let top = (row * cell_h) as f32;
                let rect = Rect::from_xywh(left, top, cell_w as f32, cell_h as f32);
                tile(item, canvas, context, rect, (zoom_x, zoom_y), ZOOM_SCALE);
            }
        })
        .expect("渲染血条特写");
    std::fs::write(format!("{OUT}/sheet_gauge.png"), bytes.as_ref()).expect("写血条特写");
}

pub fn run() {
    let harness = Harness::new();
    std::fs::create_dir_all(OUT).expect("样张目录必须可创建");
    let list = scenes();
    for item in &list {
        let bytes = harness.render(card_request(item), |kit| paint(item, kit));
        std::fs::write(format!("{OUT}/{}.png", item.name), bytes).expect("写单图");
    }
    sheet(&harness, &list);
    zoom_sheet(&harness, &list);
    println!("共 {} 张样张，目录 {}", list.len(), OUT);
}

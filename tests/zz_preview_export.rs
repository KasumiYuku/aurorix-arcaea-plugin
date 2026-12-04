use aurorix_arcaea_plugin::cards::guess::{paint, request, GuessInput, GuessStage};
use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::theme;
use aurorix_arcaea_plugin::domain::Song;
use aurorix_fx::{Effect, Recipe, Stage, STEPS};
use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, RenderRequest};

const SONG_ID: &str = "acheron";

const SEED: i64 = 2025_1120;

const GRID_SCALE: f32 = 0.6;

const OUT: &str = "/tmp/guess_preview/arcaea";

const TEXTURES: [Effect; 4] = [
    Effect::Mosaic,
    Effect::Halftone,
    Effect::Scanlines,
    Effect::PixelSort,
];

const HEROES: [(&str, Effect); 8] = [
    ("tile_shuffle", Effect::TileShuffle),
    ("voronoi", Effect::Voronoi),
    ("spotlight", Effect::Spotlight),
    ("duotone", Effect::Duotone),
    ("neon_edge", Effect::NeonEdge),
    ("prism_echo", Effect::PrismEcho),
    ("polar", Effect::Polar),
    ("glitch", Effect::Glitch),
];

fn rows() -> Vec<(&'static str, Recipe)> {
    let all = aurorix_fx::variants();
    let mut out = Vec::new();
    for (index, (name, hero)) in HEROES.iter().enumerate() {
        let candidates: Vec<&Recipe> = all
            .iter()
            .filter(|recipe| recipe.hero == *hero && recipe.complement.is_some())
            .collect();
        let picked = if candidates.is_empty() {
            Recipe {
                hero: *hero,
                complement: None,
                texture: TEXTURES[index % TEXTURES.len()],
            }
        } else {
            candidates[index % candidates.len()].clone()
        };
        out.push((*name, picked));
    }
    out
}

fn nodes(seed: i64) -> [(&'static str, GuessStage, Stage); 5] {
    [
        ("s01", GuessStage::Question, aurorix_fx::stage(seed as u64, 1)),
        ("s06", GuessStage::Question, aurorix_fx::stage(seed as u64, 6)),
        ("s10", GuessStage::Question, aurorix_fx::stage(seed as u64, 10)),
        ("s15", GuessStage::Question, aurorix_fx::stage(seed as u64, 15)),
        ("reveal", GuessStage::Answer, aurorix_fx::reveal(STEPS)),
    ]
}

fn input(recipe: &Recipe, stage: GuessStage, fx: Stage) -> GuessInput {
    GuessInput::of(
        &Song::new(String::from(SONG_ID), String::from("Acheron")),
        stage,
    )
    .with_jacket(format!("jackets/{SONG_ID}.jpg"))
    .with_round(3)
    .with_seed(SEED)
    .with_recipe(recipe.clone())
    .with_fx(fx)
    .with_code("1A2B3C")
}

#[test]
#[ignore]
fn export_preview() {
    let harness = Harness::new();
    std::fs::create_dir_all(OUT).expect("建目录");
    let plan = rows();
    for (name, recipe) in &plan {
        for (label, stage, fx) in nodes(SEED) {
            let card = harness
                .context()
                .draw(
                    request(&input(recipe, stage, fx)),
                    |canvas, kit_context| {
                        let kit = CanvasKit::with_chain(canvas, kit_context, theme::chain());
                        paint(&kit, &input(recipe, stage, fx));
                    },
                )
                .expect("渲染失败")
                .to_vec();
            std::fs::write(format!("{OUT}/{name}_{label}.jpg"), &card).expect("写单图");
        }
    }
    let (logical_w, logical_h) = GuessStage::Question.size();
    let cell_w = (logical_w as f32 * GRID_SCALE).round() as i32;
    let cell_h = (logical_h as f32 * GRID_SCALE).round() as i32;
    let grid_w = cell_w * 5;
    let grid_h = cell_h * plan.len() as i32;
    let grid = harness
        .context()
        .draw(
            RenderRequest::new(grid_w, grid_h).with_quality(90),
            |canvas, kit_context| {
                canvas.clear(aurorix_render::Color::new(0, 0, 0, 255).to_skia());
                for (row, (_, recipe)) in plan.iter().enumerate() {
                    for (col, (_, stage, fx)) in nodes(SEED).iter().enumerate() {
                        canvas.save();
                        canvas.translate((
                            (col as i32 * cell_w) as f32,
                            (row as i32 * cell_h) as f32,
                        ));
                        canvas.scale((GRID_SCALE, GRID_SCALE));
                        canvas.clip_rect(
                            Rect::from_xywh(0.0, 0.0, logical_w as f32, logical_h as f32),
                            None,
                            true,
                        );
                        let kit = CanvasKit::with_chain(canvas, kit_context, theme::chain());
                        paint(&kit, &input(recipe, *stage, *fx));
                        canvas.restore();
                    }
                }
            },
        )
        .expect("渲染拼图")
        .to_vec();
    std::fs::write("/tmp/guess_preview/arcaea_preview_grid.jpg", &grid).expect("写拼图");
}

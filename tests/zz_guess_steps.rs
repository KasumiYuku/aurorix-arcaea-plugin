use std::fs;

use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::pages::songs::guess::{paint, stage_of, GuessInput, GuessStage, request};
use aurorix_render::RenderFormat;

fn input(stage: GuessStage, fx: aurorix_fx::Stage) -> GuessInput {
    let seed = 20251120_i64;
    GuessInput::new(stage)
        .with_song("acheron")
        .with_jacket("jackets/acheron.jpg")
        .with_round(3)
        .with_seed(seed)
        .with_recipe(aurorix_fx::compose(seed as u64))
        .with_fx(fx)
}

#[test]
fn guess_steps() {
    let harness = Harness::new();
    let seed = 20251120_u64;
    for step in [1usize, 2, 3, 6, 10, 15] {
        let card = input(GuessStage::Question, stage_of(seed as i64, step));
        let bytes = harness.render(request(&card).with_scale(1.0).with_format(RenderFormat::Png), |kit| {
            paint(kit, &card)
        });
        fs::write(format!("/tmp/guess_step{step:02}.png"), &bytes).expect("写图");
        println!("step {step} zoom {}", stage_of(seed as i64, step).zoom);
    }
    let card = input(GuessStage::Answer, aurorix_fx::reveal(15));
    let bytes = harness.render(request(&card).with_scale(1.0).with_format(RenderFormat::Png), |kit| {
        paint(kit, &card)
    });
    fs::write("/tmp/guess_answer.png", &bytes).expect("写图");
}

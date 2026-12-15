#[path = "../../tests/common/mod.rs"]
mod common;

mod zz_arcaea_verify;

mod zz_guess_steps;
mod zz_lists_bench;
mod zz_lists_preview;
mod zz_pages_bench;
mod zz_preview200;
mod zz_preview_export;
mod zz_score_gauge_preview;
mod zz_theme_preview;
mod zz_trend_preview;

fn usage() -> ! {
    println!("用法: cargo run --example preview -- <卡片>");
    for name in [
        "arcaea-verify",
        "guess-steps",
        "lists-bench",
        "lists-preview",
        "pages-bench",
        "preview200",
        "preview-export",
        "score-gauge",
        "theme",
        "trend",
    ] {
        println!("  {name}");
    }
    std::process::exit(1)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let name = match args.next() {
        Some(name) => name,
        None => usage(),
    };
    match name.as_str() {
        "arcaea-verify" => zz_arcaea_verify::run(),
        "guess-steps" => zz_guess_steps::run(),
        "lists-bench" => zz_lists_bench::run(),
        "lists-preview" => zz_lists_preview::run(),
        "pages-bench" => zz_pages_bench::run(),
        "preview200" => zz_preview200::run(),
        "preview-export" => zz_preview_export::run(),
        "score-gauge" => zz_score_gauge_preview::run(),
        "theme" => zz_theme_preview::run(),
        "trend" => zz_trend_preview::run(),
        _ => usage(),
    }
}

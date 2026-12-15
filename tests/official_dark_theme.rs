mod common;

use aurorix_arcaea_plugin::cards::harness::{self, Harness};
use aurorix_arcaea_plugin::cards::theme::{self, DiffChip, Ink, LayerBlend, StatsBlend, Theme, ThemePage};
use aurorix_arcaea_plugin::cards::{b50, gallery};
use aurorix_arcaea_plugin::commands::theme_cmd;
use aurorix_arcaea_plugin::model::Prefs;
use aurorix_render::RenderFormat;

const DARK: &str = "official_dark";

const B50_SECTION: [&str; 9] = [
    "construct", "doodle", "glitch", "graffiti", "html", "opart", "particle", "phi", "pixel",
];

fn dark_theme() -> Theme {
    Theme::find(DARK).expect("默认主题暗侧必须能被装载")
}

fn render(input: &b50::B50Input) -> (Vec<u8>, harness::Pixels) {
    let harness = Harness::new();
    let bytes = harness.render(b50::request(input), |kit| b50::paint(kit, input));
    assert_eq!(
        harness::image_size(&bytes),
        Some((b50::CARD_WIDTH as u32, b50::CARD_HEIGHT as u32)),
        "暗侧必须还是 2600×3048"
    );
    let pixels = harness::decode(&bytes).expect("解码 b50");
    (bytes, pixels)
}

/// 六种通关态轮转的样张: PM / FR / NC / EC / HC / TL 混合.
fn mixed_input(theme: Theme) -> b50::B50Input {
    let mut input = common::b50_input_for(theme);
    const CODES: [i32; 6] = [3, 2, 1, 4, 5, 0];
    for (index, row) in input.best.iter_mut().enumerate() {
        row.clear_type = Some(CODES[index % CODES.len()]);
    }
    for (index, row) in input.recent.iter_mut().enumerate() {
        row.clear_type = Some(CODES[(index + 2) % CODES.len()]);
    }
    input
}

fn bright(pixels: &harness::Pixels, area: (u32, u32, u32, u32), threshold: u32) -> usize {
    let mut count = 0;
    let mut y = area.1;
    while y < area.1 + area.3 && y < pixels.height {
        let mut x = area.0;
        while x < area.0 + area.2 && x < pixels.width {
            let [r, g, b, _] = pixels.at(x, y);
            if (u32::from(r) + u32::from(g) + u32::from(b)) / 3 > threshold {
                count += 1;
            }
            x += 1;
        }
        y += 1;
    }
    count
}

fn mean_luma(pixels: &harness::Pixels, area: (u32, u32, u32, u32)) -> f64 {
    let mut sum = 0.0;
    let mut count = 0.0;
    let mut y = area.1;
    while y < area.1 + area.3 && y < pixels.height {
        let mut x = area.0;
        while x < area.0 + area.2 && x < pixels.width {
            let [r, g, b, _] = pixels.at(x, y);
            sum += 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
            count += 1.0;
            x += 1;
        }
        y += 1;
    }
    if count == 0.0 {
        return 0.0;
    }
    sum / count
}

fn luma_spread(pixels: &harness::Pixels, area: (u32, u32, u32, u32)) -> f64 {
    let mean = mean_luma(pixels, area);
    let mut sum = 0.0;
    let mut count = 0.0;
    let mut y = area.1;
    while y < area.1 + area.3 && y < pixels.height {
        let mut x = area.0;
        while x < area.0 + area.2 && x < pixels.width {
            let [r, g, b, _] = pixels.at(x, y);
            let luma = 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b);
            sum += (luma - mean) * (luma - mean);
            count += 1.0;
            x += 1;
        }
        y += 1;
    }
    if count <= 1.0 {
        return 0.0;
    }
    (sum / count).sqrt()
}

#[test]
fn case_dark_theme_tokens_survive_serde() {
    let theme = dark_theme();
    assert_eq!(theme.label, "默认主题暗侧", "展示名");
    assert_eq!(theme.pages, vec![ThemePage::B50], "只覆盖 b50");
    assert_eq!(theme.order, Some(1), "商城排序权重");
    let b50 = theme.b50();

    // V4.2: 去掉全部纸纹, 只留干净渐变底 + 低饱和曲绘水印
    assert_eq!(b50.wall.band_blur_sigma, 0.0);
    assert_eq!(b50.wall.band_keep, 0.28);
    assert_eq!(b50.wall.band_luma_scale, 0.47);
    assert_eq!(b50.wall.band_luma_offset, 0.0);
    assert_eq!(b50.wall.band_duotone, None, "暗侧不做蓝紫双色调");
    assert_eq!(b50.wall.bloom_blend, LayerBlend::SrcOver);
    assert_eq!(b50.wall.grain_opacity, 0.0);
    assert_eq!(b50.wall.paper_tooth_opacity, 0.0);
    assert_eq!(b50.wall.paper_fiber_opacity, 0.0);
    assert_eq!(
        b50.wall.art, None,
        "不固定背景曲绘: 与默认主题一样每次从 jacket_pool 随机取"
    );
    assert_eq!(b50.wall.art_saturation, 0.55);
    assert_eq!(b50.character.glow_blend, LayerBlend::SrcOver);
    assert_eq!(b50.card.backdrop_blur_sigma, 0.0, "卡片不再做毛玻璃折射");
    assert_eq!(b50.card.glow_fade_ratio, 1.0);
    assert_eq!(b50.card.jacket_ambient_alpha, 0.0, "取消曲绘溢光");
    assert_eq!(b50.card.stroke, Ink::new(0xFF, 0xFF, 0xFF, 0x12));
    assert_eq!(b50.card.chip_rim, 0.0);
    assert_eq!(b50.stats.blend, StatsBlend::SrcOver);
    assert!((b50.stats.opacity - 0.96).abs() < 1e-6);
    assert_eq!(b50.plate.banner_desat, 0.0, "横幅保持素材原样, 不做去饱和");

    // 冷中性深炭灰 (与曲绘同色系), 不再有暖褐偏色
    assert_eq!(b50.colors.paper[0], Ink::new(0x18, 0x1B, 0x1E, 0xFF));
    assert_eq!(b50.colors.paper[3], Ink::new(0x11, 0x13, 0x15, 0xFF));
    assert_eq!(b50.colors.header_band[0], Ink::new(0x10, 0x11, 0x12, 0x22));
    assert_eq!(b50.colors.wall_veil[0], Ink::new(0x18, 0x1B, 0x1E, 0xA8));
    assert_eq!(b50.colors.wall_band_fade[4], Ink::new(0x11, 0x13, 0x15, 0xFF));
    assert_eq!(b50.colors.wall_bloom, Ink::new(0xE6, 0xEC, 0xF2, 0x0C));
    assert_eq!(b50.colors.logo_tint, Some(Ink::new(0xE8, 0xE7, 0xEC, 0xFF)));
    assert_eq!(b50.colors.plate_rim, None, "V4 名牌不画描边");
    assert_eq!(
        b50.colors.plate_banner_tint, None,
        "横幅不做 Multiply 染色"
    );
    assert_eq!(
        b50.colors.plate_banner_veil, None,
        "横幅不压暗纱"
    );
    assert_eq!(
        b50.colors.plate_under,
        Ink::new(0x00, 0x00, 0x00, 0x00),
        "横幅底衬透明, 不参与压暗"
    );
    assert_eq!(b50.colors.card_top, Ink::new(0x20, 0x20, 0x25, 0xFF), "实心哑光卡面");
    assert_eq!(b50.colors.card_bottom, Ink::new(0x1C, 0x1C, 0x21, 0xFF));
    assert_eq!(b50.colors.card_glow, Ink::new(0x00, 0x00, 0x00, 0x00), "取消顶部白棱");
    assert_eq!(b50.colors.art_glint, Ink::new(0x00, 0x00, 0x00, 0x00), "取消曲绘反光条");
    assert_eq!(
        b50.colors.diff_chip.ftr,
        DiffChip {
            bg: Ink::new(0x2B, 0x21, 0x29, 0xFF),
            fg: Ink::new(0xCC, 0xA0, 0xBA, 0xFF),
        },
        "难度胶囊回到实心低对比矿物色"
    );
    assert_eq!(b50.colors.vignette, Ink::new(0x0A, 0x0B, 0x0D, 0x24));
    assert_eq!(b50.colors.char_glow, Ink::new(0xEA, 0xE8, 0xF0, 0x16));
}

#[test]
fn case_dark_theme_inherits_classic_geometry() {
    let dark = dark_theme().b50().clone();
    let classic = theme::B50Theme::official();
    assert_eq!(dark.canvas.width, 1300.0);
    assert_eq!(dark.canvas.height, 1524.0);
    assert_eq!(dark.grid, classic.grid, "网格必须完全同构");
    assert_eq!(dark.card.corners, [18.0, 18.0, 18.0, 30.0]);
    assert_eq!(dark.card.frame, classic.card.frame);
    assert_eq!(dark.card.stroke_width, classic.card.stroke_width);
    assert_eq!(dark.card.shadow, classic.card.shadow);
    assert_eq!(dark.card.shadow_near, classic.card.shadow_near);
    assert_eq!(dark.card.jacket_size, classic.card.jacket_size);
    assert_eq!(dark.card.title_size, classic.card.title_size);
    assert_eq!(dark.card.pad, classic.card.pad);
    assert_eq!(dark.plate.max_w, classic.plate.max_w);
    assert_eq!(dark.plate.h, classic.plate.h);
    assert_eq!(dark.header.band_h, classic.header.band_h);
    assert_eq!(dark.character.top, classic.character.top);
    assert_eq!(dark.character.bottom_fade, classic.character.bottom_fade);
}

#[test]
fn case_classic_defaults_stay_byte_identical() {
    let classic = theme::B50Theme::official();
    assert_eq!(
        classic.colors.header_band,
        [
            Ink::new(0xFF, 0xFF, 0xFF, 0x62),
            Ink::new(0xFF, 0xFF, 0xFF, 0x38),
            Ink::new(0xFF, 0xFF, 0xFF, 0x00),
        ],
        "顶部色带默认值必须还是三段白"
    );
    assert_eq!(classic.colors.logo_tint, None);
    assert_eq!(classic.colors.plate_rim, None);
    assert_eq!(classic.colors.plate_banner_veil, None);
    assert_eq!(classic.colors.plate_banner_tint, None);
    assert_eq!(classic.colors.plate_under, Ink::new(0xF6, 0xF5, 0xF1, 0xFF));
    assert_eq!(classic.colors.vignette, Ink::new(0x8A, 0x7C, 0x94, 0x0A));
    assert_eq!(classic.colors.wall_bloom, Ink::new(0xE4, 0xEC, 0xFA, 0x1C));
    assert_eq!(classic.colors.wall_veil[0], Ink::new(0xF6, 0xF8, 0xFD, 0xA8));
    assert_eq!(classic.colors.wall_band_fade[4], Ink::new(0xF1, 0xF4, 0xFB, 0xFF));
    assert_eq!(
        classic.colors.diff_chip.pst,
        DiffChip {
            bg: Ink::new(0xDB, 0xEF, 0xF7, 0xFF),
            fg: Ink::new(0x10, 0x59, 0x6C, 0xFF),
        },
        "经典粉彩胶囊不许变"
    );
    assert_eq!(classic.stats.blend, StatsBlend::Multiply);
    assert!((classic.stats.opacity - 0.86).abs() < 1e-6);
    // 所有新特效默认关闭, 亮侧逐字节不变
    assert_eq!(classic.card.backdrop_blur_sigma, 0.0);
    assert_eq!(classic.card.jacket_ambient_alpha, 0.0);
    assert_eq!(classic.card.glow_fade_ratio, 1.0);
    assert_eq!(classic.card.chip_rim, 0.0);
    assert_eq!(classic.card.art_glint_width, 1.0);
    assert_eq!(classic.wall.band_blur_sigma, 0.0);
    assert_eq!(classic.wall.band_keep, 0.6);
    assert_eq!(classic.wall.band_luma_scale, 1.0);
    assert_eq!(classic.wall.band_luma_offset, 0.0);
    assert_eq!(classic.wall.band_duotone, None);
    assert_eq!(classic.wall.band_duotone_mix, 0.0);
    assert_eq!(classic.wall.grain_opacity, 0.0);
    assert_eq!(classic.wall.paper_tooth_opacity, 0.0);
    assert_eq!(classic.wall.paper_fiber_opacity, 0.0);
    assert_eq!(classic.wall.art_saturation, 1.0);
    assert_eq!(classic.wall.art_harmony, 0.0);
    assert_eq!(classic.wall.bloom_blend, LayerBlend::SrcOver);
    assert_eq!(classic.character.glow_blend, LayerBlend::SrcOver);
    assert_eq!(classic.plate.banner_desat, 0.0);
}

#[test]
fn case_dark_is_matte_sumo_paper() {
    let input = mixed_input(dark_theme());
    let started = std::time::Instant::now();
    let (_, pixels) = render(&input);
    println!("暗侧单张渲染耗时: {:?}", started.elapsed());

    // 1) 卡面: 实心哑光炭石, 完全不透明且不带顶部白棱
    let body = (150, 640, 180, 18);
    let dark_body = mean_luma(&pixels, body);
    assert!(
        (20.0..60.0).contains(&dark_body),
        "卡面必须是中性炭石(约 28 亮度), 实际 {dark_body:.1}"
    );
    let top_edge = mean_luma(&pixels, (150, 626, 200, 4));
    let bottom_edge = mean_luma(&pixels, (150, 815, 200, 4));
    assert!(
        (top_edge - bottom_edge).abs() < 6.0,
        "V4 不许再有顶部发亮白棱: 顶 {top_edge:.1} / 底 {bottom_edge:.1}"
    );
    // 卡片区域有文字/曲绘起伏, 但不存在半透明玻璃噪声
    let spread = luma_spread(&pixels, (120, 630, 300, 170));
    assert!(spread > 1.5, "卡内文字必须有明暗起伏, 实际 {spread:.2}");

    // 2) 中性: 卡片与纸面都不许偏蓝紫 (B 通道不得明显高于 R)
    let sample = pixels.at(200, 650);
    assert!(
        sample[2] <= sample[0] + 6,
        "卡面必须是中性炭色, 实际 RGB {:?}",
        &sample[..3]
    );
    let wall_px = pixels.at(40, 1600);
    assert!(
        wall_px[2] <= wall_px[0] + 6,
        "纸面必须是中性炭色, 实际 RGB {:?}",
        &wall_px[..3]
    );

    // 3) 顶部曲绘带: 压成淡石墨银灰水印 (暗但不死黑, 保留细节)
    let band_mean = mean_luma(&pixels, (1200, 120, 400, 180));
    assert!(
        (20.0..110.0).contains(&band_mean),
        "顶部水印必须落在暗银灰区间, 实际 {band_mean:.1}"
    );
    assert!(
        luma_spread(&pixels, (1200, 120, 400, 180)) > 3.0,
        "顶部水印必须是清晰插画而不是糊成一片"
    );

    // 4) 下半区不是死黑, 且与卡片同色系
    let lower = mean_luma(&pixels, (8, 2400, 60, 400));
    assert!(
        (8.0..55.0).contains(&lower),
        "下半纸面必须沉静但不死黑, 实际 {lower:.1}"
    );

    // 5) 文字可读
    assert!(bright(&pixels, (80, 30, 420, 130), 170) > 600, "Logo 必须清晰");
    assert!(bright(&pixels, (88, 470, 1500, 130), 150) > 600, "统计必须明亮");
    assert!(bright(&pixels, (88, 2960, 700, 60), 120) > 80, "页脚必须可读");
}

#[test]
fn case_dark_banner_plate_keeps_the_asset() {
    let input = mixed_input(dark_theme());
    assert!(input.badge.banner.is_some(), "样张必须带横幅");
    let (_, pixels) = render(&input);
    let plate = (88, 250, 420, 60);
    let inks = bright(&pixels, plate, 180);
    assert!(inks > 40, "名牌骨白字必须清晰, 亮像素 {inks}");
    let theme = dark_theme();
    assert_eq!(theme.b50.plate.banner_desat, 0.0, "横幅不去饱和");
    assert_eq!(theme.b50.colors.plate_banner_tint, None, "横幅不染色");
    assert_eq!(theme.b50.colors.plate_banner_veil, None, "横幅不压暗纱");
}

#[test]
fn case_gallery_puts_dark_right_after_default() {
    let options = theme_cmd::theme_options();
    let list = theme_cmd::page_options(&options, ThemePage::B50);
    assert_eq!(list[0].name, "", "默认主题永远第 1");
    assert_eq!(list[0].label, "默认主题");
    assert_eq!(list[1].name, DARK, "默认主题暗侧必须第 2");
    assert_eq!(list[1].label, "默认主题暗侧");
    let rest: Vec<&str> = list[2..].iter().map(|option| option.name.as_str()).collect();
    assert_eq!(rest, B50_SECTION, "原有 b50 主题顺序不许动");

    let score = theme_cmd::page_options(&options, ThemePage::Score);
    assert!(
        score.iter().all(|option| option.name != DARK),
        "暗侧只属于 b50, 不许串进 score 分区"
    );

    let input = theme_cmd::input_of(&options, &Prefs::default(), None, "/a");
    let section = input
        .sections
        .iter()
        .find(|section| section.label.contains("B50"))
        .expect("商城必须有 B50 分区");
    assert_eq!(section.entries[1].label, "默认主题暗侧");
    assert_eq!(section.entries[1].number, 1);

    let harness = Harness::new();
    let request = gallery::theme_request(&input).with_format(RenderFormat::Png);
    let bytes = harness.render(request, |kit| gallery::paint_theme(kit, &input));
    assert!(!bytes.is_empty(), "商城图必须出图");
    let pixels = harness::decode(&bytes).expect("解码商城图");
    assert!(!pixels.blank(), "商城图不能是空白");
}

#[test]
#[ignore = "离线导出 2600×3048 原图到 /tmp/arcaea_dark, 不压不缩"]
fn case_export_dark_png() {
    let input = mixed_input(dark_theme());
    let started = std::time::Instant::now();
    let harness = Harness::new();
    let bytes = harness.render(b50::request(&input), |kit| b50::paint(kit, &input));
    let elapsed = started.elapsed();
    let dir = std::path::PathBuf::from("/tmp/arcaea_dark");
    std::fs::create_dir_all(dir.as_path()).expect("建导出目录");
    let path = dir.join("b50-official_dark.png");
    std::fs::write(path.as_path(), &bytes).expect("写整图");
    println!("{} {} bytes, 耗时 {elapsed:?}", path.display(), bytes.len());
}

#[test]
fn case_dark_theme_passes_manifest_check() {
    let root = aurorix_arcaea_plugin::assets_root();
    let issues = theme::check(&root);
    let mine: Vec<&String> = issues.iter().filter(|item| item.contains(DARK)).collect();
    assert!(
        mine.is_empty(),
        "暗侧主题清单必须通过 lint (字段名/颜色格式): {mine:?}"
    );
}

#[test]
fn case_dark_render_cost_stays_sane() {
    let harness = Harness::new();
    let dark = mixed_input(dark_theme());
    let classic = mixed_input(Theme::official());
    let _ = harness.render(b50::request(&dark), |kit| b50::paint(kit, &dark));
    let _ = harness.render(b50::request(&classic), |kit| b50::paint(kit, &classic));
    let started = std::time::Instant::now();
    let _ = harness.render(b50::request(&dark), |kit| b50::paint(kit, &dark));
    let dark_ms = started.elapsed();
    let started = std::time::Instant::now();
    let _ = harness.render(b50::request(&classic), |kit| b50::paint(kit, &classic));
    let classic_ms = started.elapsed();
    println!("稳态单张耗时: 暗侧 {dark_ms:?} / 亮侧 {classic_ms:?}");
    assert!(
        dark_ms.as_millis() < classic_ms.as_millis() * 4 + 1500,
        "极简哑光版不许把出图成本抬高一个量级: 暗 {dark_ms:?} vs 亮 {classic_ms:?}"
    );
}

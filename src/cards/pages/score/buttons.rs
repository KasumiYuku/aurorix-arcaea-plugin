use super::*;

pub(super) fn draw_result_buttons(kit: &CanvasKit<'_>, theme: Theme) {
    let face = font_display(21.5);
    let buttons = [
        ("button/back.png", "返回", 107.05, 216.1, 68.0, 97.0),
        (
            "button/mid_button.png",
            "分享",
            637.034,
            220.0,
            66.7,
            634.034,
        ),
        ("button/retry.png", "重试", 1171.45, 217.1, 68.3, 1183.765),
    ];
    let label_up = 42.0;
    for (file, label, cx, w, h, label_x) in buttons {
        let Some(image) = themed_image(kit, theme.clone(), file) else {
            continue;
        };
        let top = SCORE_VIEW_H - h;
        let dst = srect(cx - w / 2.0, top, cx + w / 2.0, SCORE_VIEW_H);
        blit(kit, &image, None, dst, 255);
        put_center_flat(
            kit,
            &face,
            label,
            dr(label_x),
            dr(SCORE_VIEW_H - label_up),
            INK_TOP,
        );
    }
}
